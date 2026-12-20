//! Early Konami 1985-1986 arcade board drivers.
//!
//! Hardware families implemented in this module (all from audited BSD-3-Clause MAME `mame0289`
//! documentation and board schematics):
//! - `gberet` (`gberet`, `rushatck`, `gberetb`, `mrgoemon`): Z80 + Konami `K005849` (or bootleg
//!   discrete video/interrupt logic for `gberetb`) + TI SN76489A, 240x224 horizontal, 512x256
//!   row-scrolled tilemap with foreground category priority, 16x16 sprites, RGB332 color PROM.
//! - `jailbrek` (`jailbrek`, `jailbrekb`, `manhatan`): Konami-1 encrypted MC6809E + `K005849` +
//!   TI SN76489A + Sanyo VLM5030 LPC speech, 240x224 horizontal, row/col scroll tilemap + sprites,
//!   2-PROM RGB444 palette.
//! - `finalizr` (`finalizr`, `finalizra`, `finalizrb`): Konami-1 encrypted MC6809E + TI SN76489A +
//!   MCS-48 (`M58715` / `I8749`) driving an 8-bit R2R DAC, 288x224 rotated 90 degrees, scrolling
//!   background + fixed status foreground tilemaps + multi-size sprites, 2-PROM RGB444 palette.
//! - `ironhors` (`ironhors`, `ironhorsh`, `dairesya`, `farwest`): MC6809E + Z80 sound + Yamaha
//!   YM2203 OPN/SSG, 240x224 horizontal, row-scrolled tilemap + multi-size sprites (plus `farwest`
//!   bootleg memory/tile/sprite layout), 3-PROM RGB444 palette.
//! - `scotrsht` (`scotrsht`): MC6809E + Z80 sound + Yamaha YM2203 OPN/SSG, 256x224 rotated 90
//!   degrees, column-scrolled tilemap + 16x16 sprites, 3-PROM RGB444 palette.
//! - `kontest` (`kontest`): Konami Test Board (GX800), Z80 + dual stereo TI SN76489A, 256x224
//!   horizontal, RAM-based 2bpp tilemap, RGB332 PROM.
//! - `mogura` (`mogura`): Mogura Desse (GX141), Z80 + dual stereo 4-bit R2R DAC, 320x224 horizontal,
//!   RAM-based 2bpp tilemap with custom column mapping, RGB332 PROM, 4-player inputs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DAC, DOUBLE, SN76489, VLM5030, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6809::{Bus as M6809Bus, cc as m6809_cc};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_state::{StateIo, Stateful};
use forge_vlm5030::Vlm5030;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::shared::{
    DcBlocker, K005849, Konami1Cpu, Sn76489Stream, decode_konami_rgb332_prom,
    decode_konami_rgb444_2prom, decode_konami_rgb444_3prom, load_region_padded, samples_for_frame,
    scale_cycles, swap_halves,
};
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// All early Konami 1985-1986 board driver factories exported by this module.
pub static DRIVERS: &[DriverFactory] = &[
    DriverFactory {
        driver_id: "gberet",
        family_name: "Konami Green Beret / Rush'n Attack / Mr. Goemon (GX577/GX621)",
        create: create_gberet,
    },
    DriverFactory {
        driver_id: "jailbrek",
        family_name: "Konami Jail Break / Manhattan 24 Bunsyo (GX507)",
        create: create_jailbrek,
    },
    DriverFactory {
        driver_id: "finalizr",
        family_name: "Konami Finalizer: Super Transformation (GX523)",
        create: create_finalizr,
    },
    DriverFactory {
        driver_id: "ironhors",
        family_name: "Konami Iron Horse / Dai Ressya Goutou / Far West (GX560)",
        create: create_ironhors,
    },
    DriverFactory {
        driver_id: "scotrsht",
        family_name: "Konami Scooter Shooter (GX545)",
        create: create_scotrsht,
    },
    DriverFactory {
        driver_id: "kontest",
        family_name: "Konami Test Board (GX800)",
        create: create_kontest,
    },
    DriverFactory {
        driver_id: "mogura",
        family_name: "Konami Mogura Desse (GX141)",
        create: create_mogura,
    },
];

// ---------------------------------------------------------------------------
// Shared Input, DIP, CPU, Video, and Audio Helpers
// ---------------------------------------------------------------------------

/// Merges digital pad bits with left analog stick directions (`+X` = right, `+Y` = up) for
/// out-of-the-box modern gamepad support.
#[inline]
fn read_pad_with_stick(input: &FrameInput, player: usize) -> u16 {
    let idx = player.min(3);
    let mut bits = input.pads[idx].0;
    let lx = input.axes[idx][0];
    let ly = input.axes[idx][1];
    const DEADZONE: i16 = 8_192;
    if lx < -DEADZONE {
        bits |= ArcadePad::LEFT;
    } else if lx > DEADZONE {
        bits |= ArcadePad::RIGHT;
    }
    if ly > DEADZONE {
        bits |= ArcadePad::UP;
    } else if ly < -DEADZONE {
        bits |= ArcadePad::DOWN;
    }
    bits
}

/// Applies explicit runtime or config DIP overrides, falling back to `default` when zero.
#[inline]
const fn dip_override(frame_dip: u8, config_dip: u8, default: u8) -> u8 {
    if frame_dip != 0 {
        frame_dip
    } else if config_dip != 0 {
        config_dip
    } else {
        default
    }
}

/// Packs a standard Konami 8-bit system port (`KONAMI8_SYSTEM_10` / `KONAMI8_SYSTEM_UNK`):
/// bit 0 = Coin 1, bit 1 = Coin 2, bit 2 = Service 1, bit 3 = Start 1, bit 4 = Start 2
/// (all active-low).
#[inline]
fn pack_konami_system(input: &FrameInput) -> u8 {
    let p1 = input.pads[0].0;
    let p2 = input.pads[1].0;
    let mut v = 0xFFu8;
    if (p1 & ArcadePad::COIN) != 0 {
        v &= !0x01;
    }
    if (p2 & ArcadePad::COIN) != 0 {
        v &= !0x02;
    }
    if (p1 & ArcadePad::SERVICE) != 0 {
        v &= !0x04;
    }
    if (p1 & ArcadePad::START) != 0 {
        v &= !0x08;
    }
    if (p2 & ArcadePad::START) != 0 {
        v &= !0x10;
    }
    v
}

/// Packs a standard Konami 8-bit player port (`KONAMI8_LR_40` active-low):
/// bit 0 = Left, bit 1 = Right, bit 2 = Up, bit 3 = Down, bits 4..=6 = Buttons 1..=3.
#[inline]
fn pack_konami_player(input: &FrameInput, player: usize, buttons: u8) -> u8 {
    let p = read_pad_with_stick(input, player);
    let mut v = 0xFFu8;
    if (p & ArcadePad::LEFT) != 0 {
        v &= !0x01;
    }
    if (p & ArcadePad::RIGHT) != 0 {
        v &= !0x02;
    }
    if (p & ArcadePad::UP) != 0 {
        v &= !0x04;
    }
    if (p & ArcadePad::DOWN) != 0 {
        v &= !0x08;
    }
    if buttons >= 1 && (p & ArcadePad::BTN1) != 0 {
        v &= !0x10;
    }
    if buttons >= 2 && (p & ArcadePad::BTN2) != 0 {
        v &= !0x20;
    }
    if buttons >= 3 && (p & ArcadePad::BTN3) != 0 {
        v &= !0x40;
    }
    v
}

/// Computes normalized 4-bit resistor ladder RGB weights (matching MAME `compute_resistor_weights`
/// with auto-scaling to `0..=255`).
fn combine_4bit_resistors(resistances: [f64; 4], b0: u8, b1: u8, b2: u8, b3: u8) -> u8 {
    let g0 = 1.0 / resistances[0];
    let g1 = 1.0 / resistances[1];
    let g2 = 1.0 / resistances[2];
    let g3 = 1.0 / resistances[3];
    let g_sum = g0 + g1 + g2 + g3;
    let active = f64::from(b0 & 1) * g0
        + f64::from(b1 & 1) * g1
        + f64::from(b2 & 1) * g2
        + f64::from(b3 & 1) * g3;
    ((active / g_sum) * 255.0 + 0.5).clamp(0.0, 255.0) as u8
}

/// Decodes one pixel (`0..=15`) from a 4bpp MSB-packed 8x8 tile (`gfx_8x8x4_packed_msb`).
#[inline]
fn decode_4bpp_msb_8x8(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    if rom.is_empty() {
        return 0;
    }
    let tile_count = (rom.len() / 32).max(1);
    let base = (code % tile_count) * 32 + y * 4 + (x >> 1);
    let b = rom[base];
    if (x & 1) == 0 { (b >> 4) & 0x0F } else { b & 0x0F }
}

/// Decodes one pixel (`0..=15`) from a 4bpp MSB-packed 16x16 sprite arranged as a 2x2 row-major
/// group of 8x8 tiles (`gfx_8x8x4_row_2x2_group_packed_msb`, `ironhors_spritelayout`,
/// `scotrsht` `spritelayout`).
#[inline]
fn decode_4bpp_msb_16x16(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    if rom.is_empty() {
        return 0;
    }
    let sprite_count = (rom.len() / 128).max(1);
    let sub = ((y >> 3) << 1) | (x >> 3);
    let base = (code % sprite_count) * 128 + sub * 32 + (y & 7) * 4 + ((x & 7) >> 1);
    let b = rom[base];
    if (x & 1) == 0 { (b >> 4) & 0x0F } else { b & 0x0F }
}

/// Decodes one pixel (`0..=15`) from a 4-plane separated 16x16 sprite (`gberetb_spritelayout` /
/// `farwest_spritelayout`, 4 planes of `0x4000` bytes each, 32 bytes per sprite per plane).
#[inline]
fn decode_4plane_16x16(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    if rom.len() < 0x10000 {
        return 0;
    }
    let idx = code & 0x1FF;
    let byte_off = idx * 32 + y + if x >= 8 { 16 } else { 0 };
    let bit = 7 - (x & 7);
    let p0 = (rom[byte_off] >> bit) & 1;
    let p1 = (rom[0x4000 + byte_off] >> bit) & 1;
    let p2 = (rom[0x8000 + byte_off] >> bit) & 1;
    let p3 = (rom[0xC000 + byte_off] >> bit) & 1;
    (p0 << 3) | (p1 << 2) | (p2 << 1) | p3
}

/// Decodes one pixel (`0..=15`) from a 4-plane separated 8x8 sprite (`farwest_spritelayout2`,
/// 4 planes of `0x4000` bytes each, 8 bytes per tile per plane).
#[inline]
fn decode_4plane_8x8(rom: &[u8], code: usize, x: usize, y: usize) -> u8 {
    if rom.len() < 0x10000 {
        return 0;
    }
    let idx = code & 0x7FF;
    let byte_off = idx * 8 + y;
    let bit = 7 - (x & 7);
    let p0 = (rom[byte_off] >> bit) & 1;
    let p1 = (rom[0x4000 + byte_off] >> bit) & 1;
    let p2 = (rom[0x8000 + byte_off] >> bit) & 1;
    let p3 = (rom[0xC000 + byte_off] >> bit) & 1;
    (p0 << 3) | (p1 << 2) | (p2 << 1) | p3
}

/// Plots an RGBA pixel directly into a `Framebuffer` at `(x, y)` without bounds branches when
/// callers already clip.
#[inline]
fn set_fb_pixel(fb: &mut Framebuffer, x: usize, y: usize, rgba: [u8; 4]) {
    let w = fb.width() as usize;
    let h = fb.height() as usize;
    if x < w && y < h {
        let off = (y * w + x) * 4;
        fb.rgba_mut()[off..off + 4].copy_from_slice(&rgba);
    }
}

/// Executes one MC6809E / Konami-1 instruction while honoring MAME `HOLD_LINE` auto-clear
/// semantics for `irq_hold` and `firq_hold`.
fn step_m6809_hold(
    cpu: &mut Konami1Cpu,
    bus: &mut impl M6809Bus,
    irq_hold: &mut bool,
    firq_hold: &mut bool,
) -> u32 {
    let cc_before = cpu.cpu.cc;
    let firq_ready = *firq_hold && (cc_before & m6809_cc::F) == 0;
    let irq_ready = *irq_hold && (cc_before & m6809_cc::I) == 0 && !firq_ready;
    let cycles = cpu.step(bus);
    if firq_ready && (cpu.cpu.cc & m6809_cc::F) != 0 {
        let vec = u16::from_be_bytes([bus.read(0xFFF6), bus.read(0xFFF7)]);
        if cpu.cpu.pc == vec {
            *firq_hold = false;
            cpu.set_firq(false);
        }
    } else if irq_ready && (cpu.cpu.cc & m6809_cc::I) != 0 {
        let vec = u16::from_be_bytes([bus.read(0xFFF8), bus.read(0xFFF9)]);
        if cpu.cpu.pc == vec {
            *irq_hold = false;
            cpu.set_irq(false);
        }
    }
    cycles
}

/// Runs `target_cycles` on a `Konami1Cpu` with `HOLD_LINE` interrupt auto-clear semantics.
fn run_m6809_hold(
    cpu: &mut Konami1Cpu,
    bus: &mut impl M6809Bus,
    irq_hold: &mut bool,
    firq_hold: &mut bool,
    target_cycles: u32,
) -> u32 {
    let mut done = 0u32;
    while done < target_cycles {
        done = done.saturating_add(step_m6809_hold(cpu, bus, irq_hold, firq_hold));
    }
    done
}

/// Native-rate mono runner for `forge_ym2203::Ym2203` (OPN + SSG) with DC blocking.
#[derive(Clone)]
struct Ym2203LocalRunner {
    chip: Ym2203,
    /// The routes of the FM and of each SSG channel.
    routes: (f64, f64),
    clock_frac: u64,
    dc: DcBlocker,
    buf: Vec<i16>,
}

impl Ym2203LocalRunner {
    fn new(routes: (f64, f64)) -> Self {
        Self {
            chip: Ym2203::new(),
            routes,
            clock_frac: 0,
            dc: DcBlocker::new(),
            buf: Vec::with_capacity(1024),
        }
    }

    fn reset(&mut self) {
        self.chip.reset();
        self.clock_frac = 0;
        self.dc.reset();
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn advance_clocks(&mut self, clocks: u64, render_audio: bool) {
        let step = u64::from(self.chip.clocks_per_sample());
        self.clock_frac = self.clock_frac.saturating_add(clocks);
        let n = (self.clock_frac / step) as u32;
        if n == 0 {
            return;
        }
        self.clock_frac %= step;
        if render_audio {
            let (fm, ssg) = (route(self.routes.0, YM2203_FM), route(self.routes.1, YM2203_SSG));
            for _ in 0..n {
                let ac = self.dc.step(self.chip.step_sample_mixed(fm, ssg) as f32);
                self.buf.push(half(ac as i32));
            }
        } else {
            self.chip.step_timers_only(n);
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for Ym2203LocalRunner {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"YM2R", 1, |io, _| {
            self.chip.state(io);
            self.clock_frac.state(io);
            self.dc.state(io);
        });
    }
}

// ===========================================================================
// 1. GREEN BERET / RUSH'N ATTACK / MR. GOEMON (`gberet`, `rushatck`, `gberetb`, `mrgoemon`)
// ===========================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum GberetVariant {
    Standard,
    MrGoemon,
    Bootleg,
}

struct GberetDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    variant: GberetVariant,
    main_rom: Vec<u8>,
    tiles_rom: Vec<u8>,
    sprites_rom: Vec<u8>,
    palette: Palette,
    char_lut: [u8; 0x100],
    sprite_lut: [u8; 0x100],

    z80: Z80Cpu,
    k005849: K005849,
    sn: Sn76489Stream,

    colorram: [u8; 0x800],
    videoram: [u8; 0x800],
    // Standard: $D000-$D0FF = spriteram2, $D100-$D1FF = spriteram, $D200-$DFFF = work RAM.
    // Bootleg: $D000-$DFFF = work RAM.
    ram: [u8; 0x1000],
    // Bootleg-only extra RAM at $E000-$E03F and $E800-$E9FF ($E900-$E9FF = spriteram).
    boot_e000: [u8; 0x40],
    boot_e800: [u8; 0x200],
    boot_scroll: [u16; 32],
    boot_flipscreen: bool,
    boot_irq_line: bool,
    boot_nmi_line: bool,
    boot_nmi_acc: u64,

    sound_latch: u8,
    rom_bank: u8,
    audio_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct GberetBus<'a> {
    variant: GberetVariant,
    main_rom: &'a [u8],
    colorram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    ram: &'a mut [u8; 0x1000],
    boot_e000: &'a mut [u8; 0x40],
    boot_e800: &'a mut [u8; 0x200],
    boot_scroll: &'a mut [u16; 32],
    boot_flipscreen: &'a mut bool,
    boot_irq_line: &'a mut bool,
    boot_nmi_line: &'a mut bool,
    k005849: &'a mut K005849,
    sn: &'a mut Sn76489Stream,
    sound_latch: &'a mut u8,
    rom_bank: &'a mut u8,
    frame_start_z80: u64,
    frame_cpu_cycles: u64,
    frame_sn_clocks: u64,
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl GberetBus<'_> {
    #[inline]
    fn sn_offset(&self, at: u64) -> u64 {
        let elapsed = at.saturating_sub(self.frame_start_z80);
        ((elapsed.saturating_mul(self.frame_sn_clocks)) / self.frame_cpu_cycles.max(1))
            .min(self.frame_sn_clocks)
    }
}

impl Z80Bus for GberetBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xBFFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.colorram[usize::from(address - 0xC000)],
            0xC800..=0xCFFF => self.videoram[usize::from(address - 0xC800)],
            0xD000..=0xDFFF => self.ram[usize::from(address - 0xD000)],
            0xE000..=0xE03F => {
                if self.variant == GberetVariant::Bootleg {
                    self.boot_e000[usize::from(address - 0xE000)]
                } else {
                    self.k005849.scrollram[usize::from(address - 0xE000)]
                }
            }
            0xE800..=0xE9FF if self.variant == GberetVariant::Bootleg => {
                self.boot_e800[usize::from(address - 0xE800)]
            }
            0xF200 => self.dsw2,
            0xF400 if self.variant != GberetVariant::Bootleg => self.dsw3,
            0xF600 => {
                if self.variant == GberetVariant::Bootleg {
                    self.p2
                } else {
                    self.dsw1
                }
            }
            0xF601 => {
                if self.variant == GberetVariant::Bootleg {
                    self.dsw1
                } else {
                    self.p2
                }
            }
            0xF602 => self.p1,
            0xF603 => self.system,
            0xF800 if self.variant == GberetVariant::Bootleg => {
                *self.boot_irq_line = false;
                0xFF
            }
            0xF800..=0xFFFF if self.variant == GberetVariant::MrGoemon => {
                let bank_off = 0xC000 + usize::from(*self.rom_bank & 7) * 0x800;
                let idx = bank_off + usize::from(address - 0xF800);
                self.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0xC000..=0xC7FF => self.colorram[usize::from(address - 0xC000)] = value,
            0xC800..=0xCFFF => self.videoram[usize::from(address - 0xC800)] = value,
            0xD000..=0xDFFF => self.ram[usize::from(address - 0xD000)] = value,
            0xE000..=0xE03F => {
                if self.variant == GberetVariant::Bootleg {
                    self.boot_e000[usize::from(address - 0xE000)] = value;
                } else {
                    self.k005849.scrollram[usize::from(address - 0xE000)] = value;
                }
            }
            0xE040..=0xE047 => {
                if self.variant == GberetVariant::Bootleg {
                    if address == 0xE044 {
                        *self.boot_flipscreen = (value & 0x08) != 0;
                    }
                } else {
                    self.k005849.ctrl_w((address & 7) as u8, value);
                }
            }
            0xE800..=0xE9FF if self.variant == GberetVariant::Bootleg => {
                self.boot_e800[usize::from(address - 0xE800)] = value;
            }
            0xF000 => {
                if self.variant == GberetVariant::MrGoemon {
                    *self.rom_bank = (value & 0xE0) >> 5;
                }
            }
            0xF200 if self.variant != GberetVariant::Bootleg => {
                *self.sound_latch = value;
            }
            0xF400 => {
                let off = self.sn_offset(at);
                if self.variant == GberetVariant::Bootleg {
                    self.sn.write(value, off);
                } else {
                    self.sn.write(*self.sound_latch, off);
                }
            }
            0xF800 if self.variant == GberetVariant::Bootleg => {
                *self.boot_nmi_line = false;
            }
            0xF900..=0xF901 if self.variant == GberetVariant::Bootleg => {
                let mut scroll = u16::from(value);
                if address == 0xF901 {
                    scroll |= 0x100;
                }
                let eff = (scroll + 64 - 8) & 0x1FF;
                self.boot_scroll[6..29].fill(eff);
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
        if self.variant == GberetVariant::Bootleg {
            *self.boot_irq_line
        } else {
            self.k005849.irq_line || self.k005849.firq_line
        }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl GberetDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let variant = match rom_set.desc.shortname {
            "mrgoemon" => GberetVariant::MrGoemon,
            "gberetb" => GberetVariant::Bootleg,
            _ => GberetVariant::Standard,
        };
        let main_size = if variant == GberetVariant::MrGoemon { 0x10000 } else { 0xC000 };
        let main_rom = load_region_padded(rom_set, "maincpu", main_size);
        let tiles_rom = load_region_padded(rom_set, "tiles", 0x4000);
        let sprites_rom = load_region_padded(rom_set, "sprites", 0x10000);
        let proms = load_region_padded(rom_set, "proms", 0x220);

        let palette = decode_konami_rgb332_prom(&proms[0..0x20]);
        let mut char_lut = [0u8; 0x100];
        let mut sprite_lut = [0u8; 0x100];
        for i in 0..0x100 {
            char_lut[i] = (proms[0x20 + i] & 0x0F) | 0x10;
            sprite_lut[i] = proms[0x120 + i] & 0x0F;
        }

        let sn_clock = if variant == GberetVariant::Bootleg { 1_666_667 } else { 1_536_000 };
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            variant,
            main_rom,
            tiles_rom,
            sprites_rom,
            palette,
            char_lut,
            sprite_lut,
            z80: crate::z80::power_on(),
            k005849: K005849::new(),
            sn: Sn76489Stream::new(sn_clock),
            colorram: [0; 0x800],
            videoram: [0; 0x800],
            ram: [0; 0x1000],
            boot_e000: [0; 0x40],
            boot_e800: [0; 0x200],
            boot_scroll: [0; 32],
            boot_flipscreen: false,
            boot_irq_line: false,
            boot_nmi_line: false,
            boot_nmi_acc: 0,
            sound_latch: 0,
            rom_bank: 0,
            audio_frac: 0.0,
            fb: Framebuffer::new(240, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn build_dips(&self, input: &FrameInput) -> (u8, u8, u8) {
        let mut dsw1_def = 0xFFu8;
        if self.config.free_play {
            dsw1_def &= 0xF0;
        }
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, dsw1_def);

        let bonus = if self.variant == GberetVariant::MrGoemon { 0x18 } else { 0x08 };
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let dsw2_def = 0x02 | bonus | diff; // 3 lives, upright, demo sounds on
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, dsw2_def);

        let mut dsw3 = 0xFFu8;
        if self.variant == GberetVariant::MrGoemon
            && (input.service_active || input.pads[0].has(ArcadePad::TEST))
        {
            dsw3 &= !0x04;
        }
        (dsw1, dsw2, dsw3)
    }

    #[inline]
    fn decode_tile_pixel(&self, code: usize, x: usize, y: usize) -> u8 {
        if self.variant == GberetVariant::Bootleg {
            // gberetb_charlayout: xoffset = [6*4, 7*4, 0*4, 1*4, 2*4, 3*4, 4*4, 5*4]
            const X_NIB: [usize; 8] = [6, 7, 0, 1, 2, 3, 4, 5];
            let nib = X_NIB[x];
            let base = (code & 0x1FF) * 32 + y * 4 + (nib >> 1);
            let b = self.tiles_rom[base];
            if (nib & 1) == 0 { (b >> 4) & 0x0F } else { b & 0x0F }
        } else {
            decode_4bpp_msb_8x8(&self.tiles_rom, code, x, y)
        }
    }

    #[inline]
    fn row_scroll(&self, row: usize) -> usize {
        if self.variant == GberetVariant::Bootleg {
            usize::from(self.boot_scroll[row & 31])
        } else {
            let r = row & 31;
            usize::from(self.k005849.scrollram[r])
                | (usize::from(self.k005849.scrollram[r | 0x20] & 1) << 8)
        }
    }

    fn render_tilemap(&mut self, fg_only: bool) {
        let flip = if self.variant == GberetVariant::Bootleg {
            self.boot_flipscreen
        } else {
            self.k005849.flipscreen
        };

        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            let row = my >> 3;
            let scroll_x = self.row_scroll(row);
            let tile_y = row << 6;
            let local_y = my & 7;

            for vx in 0..240usize {
                let mx = if flip { 255 - (vx + 8) } else { vx + 8 };
                let tmx = (mx + scroll_x) & 0x1FF;
                let tile_idx = tile_y | (tmx >> 3);
                let attr = self.colorram[tile_idx];
                if fg_only && (attr & 0x80) != 0 {
                    continue;
                }
                let code = usize::from(self.videoram[tile_idx]) | (usize::from(attr & 0x40) << 2);
                let color = usize::from(attr & 0x0F);
                let fx = if (attr & 0x10) != 0 { 7 - (tmx & 7) } else { tmx & 7 };
                let fy = if (attr & 0x20) != 0 { 7 - local_y } else { local_y };
                let pen = self.decode_tile_pixel(code, fx, fy);
                let pal_idx = usize::from(self.char_lut[color * 16 + usize::from(pen)]);
                if fg_only && (pal_idx & 0x0F) == 0 {
                    continue;
                }
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }
    }

    fn render_sprites(&mut self) {
        if self.variant == GberetVariant::Bootleg {
            let flip = self.boot_flipscreen;
            for step in (0..0x100usize).step_by(4).rev() {
                let sr = &self.boot_e800[0x100..0x200];
                if sr[step + 1] == 0 {
                    continue;
                }
                let attr = sr[step + 3];
                let code = usize::from(sr[step]) | (usize::from(attr & 0x40) << 2);
                let color = usize::from(attr & 0x0F);
                let mut sx = i32::from(sr[step + 2]) - 2 * i32::from(attr & 0x80);
                let mut sy = 240 - i32::from(sr[step + 1]);
                let mut flipx = (attr & 0x10) != 0;
                let mut flipy = (attr & 0x20) != 0;
                if flip {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                for py in 0..16usize {
                    let my = sy + py as i32;
                    if !(16..240).contains(&my) {
                        continue;
                    }
                    let src_y = if flipy { 15 - py } else { py };
                    for px in 0..16usize {
                        let mx = sx + px as i32;
                        if !(8..248).contains(&mx) {
                            continue;
                        }
                        let src_x = if flipx { 15 - px } else { px };
                        let pen = decode_4plane_16x16(&self.sprites_rom, code, src_x, src_y);
                        let pal_idx = usize::from(self.sprite_lut[color * 16 + usize::from(pen)]);
                        if (pal_idx & 0x0F) == 0 {
                            continue;
                        }
                        set_fb_pixel(
                            &mut self.fb,
                            (mx - 8) as usize,
                            (my - 16) as usize,
                            self.palette.get(pal_idx),
                        );
                    }
                }
            }
            return;
        }

        // Standard / Mr. Goemon: ctrlram[3] bit 3 selects $D000..$D0FF (m_spriteram2) vs
        // $D100..$D1FF (m_spriteram).
        let base_off = if (self.k005849.ctrl_r(3) & 0x08) != 0 { 0x000 } else { 0x100 };
        let flip = self.k005849.flipscreen;
        for offs in (0..0xC0usize).step_by(4) {
            let sy_raw = self.ram[base_off + offs + 3];
            if sy_raw == 0 {
                continue;
            }
            let attr = self.ram[base_off + offs + 1];
            let code = usize::from(self.ram[base_off + offs]) | (usize::from(attr & 0x40) << 2);
            let color = usize::from(attr & 0x0F);
            let mut sx = i32::from(self.ram[base_off + offs + 2]) - 2 * i32::from(attr & 0x80);
            let mut sy = i32::from(sy_raw);
            let mut flipx = (attr & 0x10) != 0;
            let mut flipy = (attr & 0x20) != 0;
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            for py in 0..16usize {
                let my = sy + py as i32;
                if !(16..240).contains(&my) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let mx = sx + px as i32;
                    if !(8..248).contains(&mx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = decode_4bpp_msb_16x16(&self.sprites_rom, code, src_x, src_y);
                    let pal_idx = usize::from(self.sprite_lut[color * 16 + usize::from(pen)]);
                    if (pal_idx & 0x0F) == 0 {
                        continue;
                    }
                    set_fb_pixel(
                        &mut self.fb,
                        (mx - 8) as usize,
                        (my - 16) as usize,
                        self.palette.get(pal_idx),
                    );
                }
            }
        }
    }
}

impl ArcadeDriver for GberetDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            GberetVariant::Standard => {
                "Z80 @ 3.072 MHz, Konami 005849, SN76489A @ 1.536 MHz, 240x224".to_string()
            }
            GberetVariant::MrGoemon => {
                "Z80 @ 3.072 MHz (banked), Konami 005849, SN76489A @ 1.536 MHz, 240x224".to_string()
            }
            GberetVariant::Bootleg => {
                "Z80 @ 3.333 MHz, Bootleg Video, SN76489A @ 1.667 MHz, 240x224".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (dsw1, dsw2, dsw3) = self.build_dips(input);
        let p1 = pack_konami_player(input, 0, 2);
        let p2 = if self.variant == GberetVariant::Bootleg {
            0xFF
        } else {
            pack_konami_player(input, 1, 2)
        };
        let system = if self.variant == GberetVariant::Bootleg {
            let mut v = 0xFFu8;
            if input.pads[1].has(ArcadePad::START) {
                v &= !0x10;
            }
            if input.pads[0].has(ArcadePad::START) {
                v &= !0x20;
            }
            if input.pads[0].has(ArcadePad::COIN) {
                v &= !0x40;
            }
            if input.pads[1].has(ArcadePad::COIN) {
                v &= !0x80;
            }
            v
        } else {
            pack_konami_system(input)
        };

        let refresh_hz = self.rom_set.screen.refresh_hz;
        let sample_count = samples_for_frame(refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }

        let base_cycles_per_line =
            if self.variant == GberetVariant::Bootleg { 215u32 } else { 192u32 };
        let cycles_per_line =
            u64::from(scale_cycles(base_cycles_per_line, self.config.cpu_speed_percent));
        let frame_cpu_cycles = cycles_per_line * 264;
        let frame_sn_clocks: u64 =
            if self.variant == GberetVariant::Bootleg { 28_388 } else { 25_344 };
        let frame_start_z80 = self.z80.cycles();

        for line in 0u16..264 {
            if self.variant == GberetVariant::Bootleg {
                if line == 240 {
                    self.boot_irq_line = true;
                }
                // 20 MHz / 0x8000 = 610.3515625 Hz periodic NMI across 58.709 Hz * 264 lines.
                self.boot_nmi_acc += 610_352;
                const NMI_THRESH: u64 = 15_499_176; // 58.709 * 264 * 1000
                if self.boot_nmi_acc >= NMI_THRESH {
                    self.boot_nmi_acc -= NMI_THRESH;
                    if !self.boot_nmi_line {
                        self.boot_nmi_line = true;
                        self.z80.nmi();
                    }
                }
            } else if (line & 0x0F) == 0 {
                let prev_nmi = self.k005849.nmi_line;
                let _ev = self.k005849.step_scanline(line);
                if !prev_nmi && self.k005849.nmi_line {
                    self.z80.nmi();
                }
            }

            let target = self.z80.cycles().saturating_add(cycles_per_line);
            let mut bus = GberetBus {
                variant: self.variant,
                main_rom: &self.main_rom,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                ram: &mut self.ram,
                boot_e000: &mut self.boot_e000,
                boot_e800: &mut self.boot_e800,
                boot_scroll: &mut self.boot_scroll,
                boot_flipscreen: &mut self.boot_flipscreen,
                boot_irq_line: &mut self.boot_irq_line,
                boot_nmi_line: &mut self.boot_nmi_line,
                k005849: &mut self.k005849,
                sn: &mut self.sn,
                sound_latch: &mut self.sound_latch,
                rom_bank: &mut self.rom_bank,
                frame_start_z80,
                frame_cpu_cycles,
                frame_sn_clocks,
                p1,
                p2,
                system,
                dsw1,
                dsw2,
                dsw3,
            };
            self.z80.run(&mut bus, target);
        }

        if self.variant != GberetVariant::Bootleg {
            self.k005849.end_frame();
        }

        self.sn.finish_frame_exact(
            frame_sn_clocks,
            &mut self.mixer,
            route(1.0, SN76489),
            render_audio,
        );
        if render_audio {
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_tilemap(false);
            self.render_sprites();
            self.render_tilemap(true);
        }
    }

    fn reset(&mut self) {
        self.z80.reset();
        self.k005849.reset();
        self.sn.reset();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.ram.fill(0);
        self.boot_e000.fill(0);
        self.boot_e800.fill(0);
        self.boot_scroll.fill(0);
        self.boot_flipscreen = false;
        self.boot_irq_line = false;
        self.boot_nmi_line = false;
        self.boot_nmi_acc = 0;
        self.sound_latch = 0;
        self.rom_bank = 0;
        self.audio_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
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

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"GBRT", 1, |io, _| {
            self.z80.state(io);
            self.k005849.state(io);
            self.sn.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.ram.state(io);
            self.boot_e000.state(io);
            self.boot_e800.state(io);
            self.boot_scroll.state(io);
            self.boot_flipscreen.state(io);
            self.boot_irq_line.state(io);
            self.boot_nmi_line.state(io);
            self.boot_nmi_acc.state(io);
            self.sound_latch.state(io);
            self.rom_bank.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

fn create_gberet(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(GberetDriver::new(rom_set, config)))
}

// ===========================================================================
// 2. JAIL BREAK / MANHATTAN 24 BUNSYO (`jailbrek`, `jailbrekb`, `manhatan`)
// ===========================================================================

struct JailbrekDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    tiles_rom: Vec<u8>,
    sprites_rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    palette: Palette,
    char_lut: [u8; 0x100],
    sprite_lut: [u8; 0x100],

    cpu: Konami1Cpu,
    k005849: K005849,
    sn: Sn76489Stream,
    vlm: Vlm5030,

    colorram: [u8; 0x800],
    videoram: [u8; 0x800],
    // $1000-$10BF = spriteram, $10C0-$1FFF = work RAM.
    ram: [u8; 0x1000],

    audio_frac: f64,
    vlm_buf: Vec<i16>,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct JailbrekBus<'a> {
    main_rom: &'a [u8],
    vlm_rom: &'a [u8],
    colorram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    ram: &'a mut [u8; 0x1000],
    k005849: &'a mut K005849,
    sn: &'a mut Sn76489Stream,
    vlm: &'a mut Vlm5030,
    irq_out: &'a mut bool,
    nmi_out: &'a mut bool,
    frame_cycles_done: u64,
    frame_cpu_cycles: u64,
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for JailbrekBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.colorram[usize::from(addr)],
            0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)],
            0x1000..=0x1FFF => self.ram[usize::from(addr - 0x1000)],
            0x2000..=0x203F => self.k005849.scrollram[usize::from(addr - 0x2000)],
            0x3100 => self.dsw2,
            0x3200 => self.dsw3,
            0x3300 => self.system,
            0x3301 => self.p1,
            0x3302 => self.p2,
            0x3303 => self.dsw1,
            0x6000 => u8::from(self.vlm.bsy()),
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.colorram[usize::from(addr)] = val,
            0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)] = val,
            0x1000..=0x1FFF => self.ram[usize::from(addr - 0x1000)] = val,
            0x2000..=0x203F => self.k005849.scrollram[usize::from(addr - 0x2000)] = val,
            0x2040..=0x2047 => {
                self.k005849.ctrl_w((addr & 7) as u8, val);
                *self.irq_out = self.k005849.irq_line;
                *self.nmi_out = self.k005849.nmi_line;
            }
            0x3100 => {
                let sn_off = ((self.frame_cycles_done.saturating_mul(25_344))
                    / self.frame_cpu_cycles.max(1))
                .min(25_344);
                self.sn.write(val, sn_off);
            }
            0x4000 => {
                self.vlm.set_rst((val & 0x04) != 0);
                self.vlm.set_st((val & 0x02) != 0, self.vlm_rom);
            }
            0x5000 => {
                self.vlm.write_data(val);
            }
            _ => {}
        }
    }
}

impl JailbrekDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let tiles_rom = load_region_padded(rom_set, "tiles", 0x8000);
        let sprites_rom = load_region_padded(rom_set, "sprites", 0x10000);
        let mut vlm_raw = load_region_padded(rom_set, "vlm", 0x2000);
        if rom_set.desc.shortname == "manhatan" && vlm_raw.len() >= 0x4000 {
            swap_halves(&mut vlm_raw[0..0x4000]);
        }
        // Mirror the 8 KiB VLM5030 ROM across the full 64 KiB VLM5030 address space
        // (`jailbrek.cpp::vlm_map` sets `map.global_mask(0x1fff)`).
        let mut vlm_rom = vec![0u8; 0x10000];
        for chunk in vlm_rom.as_chunks_mut::<0x2000>().0 {
            chunk.copy_from_slice(&vlm_raw[0..0x2000]);
        }

        let proms = load_region_padded(rom_set, "proms", 0x240);
        let palette = decode_konami_rgb444_2prom(&proms[0..0x40], 32);
        let mut char_lut = [0u8; 0x100];
        let mut sprite_lut = [0u8; 0x100];
        for i in 0..0x100 {
            char_lut[i] = (proms[0x40 + i] & 0x0F) | 0x10;
            sprite_lut[i] = proms[0x140 + i] & 0x0F;
        }

        // All three sets (`jailbrek`, `jailbrekb`, `manhatan`) execute Konami-1 encrypted ROMs.
        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            main_rom,
            tiles_rom,
            sprites_rom,
            vlm_rom,
            palette,
            char_lut,
            sprite_lut,
            cpu: Konami1Cpu::new(true, 0x0000),
            k005849: K005849::new(),
            sn: Sn76489Stream::new(1_536_000),
            vlm: Vlm5030::new(3_579_545),
            colorram: [0; 0x800],
            videoram: [0; 0x800],
            ram: [0; 0x1000],
            audio_frac: 0.0,
            vlm_buf: Vec::with_capacity(1024),
            fb: Framebuffer::new(240, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn build_dips(&self, input: &FrameInput) -> (u8, u8, u8) {
        let mut dsw1_def = 0xFFu8;
        if self.config.free_play {
            dsw1_def &= 0xF0;
        }
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, dsw1_def);

        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x30,
            Difficulty::Normal => 0x20,
            Difficulty::Default | Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };
        let dsw2_def = 0x01 | 0x08 | diff | 0x40; // 3 lives, upright, 30K 70K+, demo sounds on
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, dsw2_def);
        let dsw3 = 0xFFu8;
        (dsw1, dsw2, dsw3)
    }

    fn render_frame(&mut self) {
        let flip = self.k005849.flipscreen;
        let col_scroll = (self.k005849.ctrl_r(2) & 0x04) != 0;

        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            for vx in 0..240usize {
                let mx = if flip { 255 - (vx + 8) } else { vx + 8 };
                let (tmx, tmy) = if col_scroll {
                    let c = (mx >> 4) & 31;
                    let sy = usize::from(self.k005849.scrollram[c])
                        | (usize::from(self.k005849.scrollram[c | 0x20] & 1) << 8);
                    (mx & 0x1FF, (my + sy) & 0xFF)
                } else {
                    let r = (my >> 3) & 31;
                    let sx = usize::from(self.k005849.scrollram[r])
                        | (usize::from(self.k005849.scrollram[r | 0x20] & 1) << 8);
                    ((mx + sx) & 0x1FF, my & 0xFF)
                };
                let tile_idx = ((tmy >> 3) << 6) | (tmx >> 3);
                let attr = self.colorram[tile_idx];
                let code = usize::from(self.videoram[tile_idx]) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let pen = decode_4bpp_msb_8x8(&self.tiles_rom, code, tmx & 7, tmy & 7);
                let pal_idx = usize::from(self.char_lut[color * 16 + usize::from(pen)]);
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }

        // Sprites at $1000..=$10BF (48 sprites, 4 bytes each).
        for offs in (0..0xC0usize).step_by(4) {
            let attr = self.ram[offs + 1];
            let code = usize::from(self.ram[offs]) | (usize::from(attr & 0x40) << 2);
            let color = usize::from(attr & 0x0F);
            let mut flipx = (attr & 0x10) != 0;
            let mut flipy = (attr & 0x20) != 0;
            let mut sx = i32::from(self.ram[offs + 2]) - (i32::from(attr & 0x80) << 1);
            let mut sy = i32::from(self.ram[offs + 3]);
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            for py in 0..16usize {
                let my = sy + py as i32;
                if !(16..240).contains(&my) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let mx = sx + px as i32;
                    if !(8..248).contains(&mx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = decode_4bpp_msb_16x16(&self.sprites_rom, code, src_x, src_y);
                    let pal_idx = usize::from(self.sprite_lut[color * 16 + usize::from(pen)]);
                    if (pal_idx & 0x0F) == 0 {
                        continue;
                    }
                    set_fb_pixel(
                        &mut self.fb,
                        (mx - 8) as usize,
                        (my - 16) as usize,
                        self.palette.get(pal_idx),
                    );
                }
            }
        }
    }
}

impl ArcadeDriver for JailbrekDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Konami-1 (MC6809E) @ 1.536 MHz, Konami 005849, SN76489A + VLM5030, 240x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (dsw1, dsw2, dsw3) = self.build_dips(input);
        let p1 = pack_konami_player(input, 0, 2);
        let p2 = pack_konami_player(input, 1, 2);
        let system = pack_konami_system(input);

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }
        self.vlm_buf.clear();

        let cycles_per_line = scale_cycles(96, self.config.cpu_speed_percent);
        let frame_cpu_cycles = u64::from(cycles_per_line) * 264;
        let mut frame_cycles_done = 0u64;
        let mut samples_emitted = 0usize;

        for line in 0u16..264 {
            if (line & 0x0F) == 0 {
                let _ev = self.k005849.step_scanline(line);
                self.cpu.set_irq(self.k005849.irq_line);
                self.cpu.set_nmi(self.k005849.nmi_line);
            }

            let mut line_done = 0u32;
            while line_done < cycles_per_line {
                let mut irq_out = self.k005849.irq_line;
                let mut nmi_out = self.k005849.nmi_line;
                let mut bus = JailbrekBus {
                    main_rom: &self.main_rom,
                    vlm_rom: &self.vlm_rom,
                    colorram: &mut self.colorram,
                    videoram: &mut self.videoram,
                    ram: &mut self.ram,
                    k005849: &mut self.k005849,
                    sn: &mut self.sn,
                    vlm: &mut self.vlm,
                    irq_out: &mut irq_out,
                    nmi_out: &mut nmi_out,
                    frame_cycles_done,
                    frame_cpu_cycles,
                    p1,
                    p2,
                    system,
                    dsw1,
                    dsw2,
                    dsw3,
                };
                let step = self.cpu.step(&mut bus);
                self.cpu.set_irq(irq_out);
                self.cpu.set_nmi(nmi_out);
                line_done = line_done.saturating_add(step);
                frame_cycles_done = frame_cycles_done.saturating_add(u64::from(step));
            }

            let target_samples = ((usize::from(line) + 1) * sample_count) / 264;
            while samples_emitted < target_samples {
                let s = self.vlm.step_output_sample(&self.vlm_rom, DEFAULT_SAMPLE_RATE);
                if render_audio {
                    self.vlm_buf.push(s);
                }
                samples_emitted += 1;
            }
        }

        self.k005849.end_frame();
        self.sn.finish_frame_exact(25_344, &mut self.mixer, route(1.0, SN76489), render_audio);
        if render_audio {
            self.mixer.mix_mono(&self.vlm_buf, route(1.0, VLM5030));
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.k005849.reset();
        self.sn.reset();
        self.vlm.reset();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.ram.fill(0);
        self.audio_frac = 0.0;
        self.vlm_buf.clear();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut irq_out = false;
        let mut nmi_out = false;
        let mut bus = JailbrekBus {
            main_rom: &self.main_rom,
            vlm_rom: &self.vlm_rom,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            ram: &mut self.ram,
            k005849: &mut self.k005849,
            sn: &mut self.sn,
            vlm: &mut self.vlm,
            irq_out: &mut irq_out,
            nmi_out: &mut nmi_out,
            frame_cycles_done: 0,
            frame_cpu_cycles: 25_344,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x59,
            dsw3: 0xFF,
        };
        self.cpu.reset(&mut bus);
        self.cpu.set_irq(false);
        self.cpu.set_firq(false);
        self.cpu.set_nmi(false);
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
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JLBR", 1, |io, _| {
            self.cpu.state(io);
            self.k005849.state(io);
            self.sn.state(io);
            self.vlm.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.ram.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

fn create_jailbrek(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(JailbrekDriver::new(rom_set, config)))
}

// ===========================================================================
// 3. FINALIZER: SUPER TRANSFORMATION (`finalizr`, `finalizra`, `finalizrb`)
// ===========================================================================

struct FinalizrDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    is_bootleg: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    palette: Palette,
    char_lut: [u8; 0x100],
    sprite_lut: [u8; 0x100],

    main_cpu: Konami1Cpu,
    audio_cpu: Mcs48Cpu,
    sn: Sn76489Stream,
    dac_dc: DcBlocker,

    colorram: [[u8; 0x400]; 2],
    videoram: [[u8; 0x400]; 2],
    spriteram: [[u8; 0x200]; 2],
    work_ram: [[u8; 0x600]; 2],

    scroll: u8,
    charbank: u8,
    spriterambank: u8,
    flipscreen: bool,
    nmi_enable: bool,
    irq_enable: bool,
    irq_hold: bool,

    sound_latch: u8,
    audio_irq: bool,
    dac_val: u8,
    mcu_cycle_acc: u64,
    audio_frac: f64,
    dac_buf: Vec<i16>,

    fb: Framebuffer,
    mixer: AudioMixer,
}

struct FinalizrMainBus<'a> {
    main_rom: &'a [u8],
    colorram: &'a mut [[u8; 0x400]; 2],
    videoram: &'a mut [[u8; 0x400]; 2],
    spriteram: &'a mut [[u8; 0x200]; 2],
    work_ram: &'a mut [[u8; 0x600]; 2],
    scroll: &'a mut u8,
    charbank: &'a mut u8,
    spriterambank: &'a mut u8,
    flipscreen: &'a mut bool,
    nmi_enable: &'a mut bool,
    irq_enable: &'a mut bool,
    sound_latch: &'a mut u8,
    audio_irq: &'a mut bool,
    sn: &'a mut Sn76489Stream,
    frame_cycles_done: u64,
    frame_cpu_cycles: u64,
    in_vblank: bool,
    p1: u8,
    p2: u8,
    system_base: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for FinalizrMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0800 => self.dsw3,
            0x0808 => self.dsw2,
            0x0810 => {
                // Bit 7 is active-low VBlank (`0` during VBlank, `1` during active display).
                if self.in_vblank { self.system_base & !0x80 } else { self.system_base | 0x80 }
            }
            0x0811 => self.p1,
            0x0812 => self.p2,
            0x0813 => self.dsw1,
            0x2000..=0x23FF => self.colorram[0][usize::from(addr - 0x2000)],
            0x2400..=0x27FF => self.videoram[0][usize::from(addr - 0x2400)],
            0x2800..=0x2BFF => self.colorram[1][usize::from(addr - 0x2800)],
            0x2C00..=0x2FFF => self.videoram[1][usize::from(addr - 0x2C00)],
            0x3000..=0x31FF => self.spriteram[0][usize::from(addr - 0x3000)],
            0x3200..=0x37FF => self.work_ram[0][usize::from(addr - 0x3200)],
            0x3800..=0x39FF => self.spriteram[1][usize::from(addr - 0x3800)],
            0x3A00..=0x3FFF => self.work_ram[1][usize::from(addr - 0x3A00)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0001 => *self.scroll = val,
            0x0003 => {
                *self.charbank = val & 0x03;
                *self.spriterambank = (val >> 3) & 0x01;
            }
            0x0004 => {
                *self.nmi_enable = (val & 0x01) != 0;
                *self.irq_enable = (val & 0x02) != 0;
                *self.flipscreen = (val & 0x08) != 0;
            }
            0x081A => {
                let sn_off = ((self.frame_cycles_done.saturating_mul(25_344))
                    / self.frame_cpu_cycles.max(1))
                .min(25_344);
                self.sn.write(val, sn_off);
            }
            0x081C => *self.audio_irq = true,
            0x081D => *self.sound_latch = val,
            0x2000..=0x23FF => self.colorram[0][usize::from(addr - 0x2000)] = val,
            0x2400..=0x27FF => self.videoram[0][usize::from(addr - 0x2400)] = val,
            0x2800..=0x2BFF => self.colorram[1][usize::from(addr - 0x2800)] = val,
            0x2C00..=0x2FFF => self.videoram[1][usize::from(addr - 0x2C00)] = val,
            0x3000..=0x31FF => self.spriteram[0][usize::from(addr - 0x3000)] = val,
            0x3200..=0x37FF => self.work_ram[0][usize::from(addr - 0x3200)] = val,
            0x3800..=0x39FF => self.spriteram[1][usize::from(addr - 0x3800)] = val,
            0x3A00..=0x3FFF => self.work_ram[1][usize::from(addr - 0x3A00)] = val,
            _ => {}
        }
    }
}

struct FinalizrAudioBus<'a> {
    rom: &'a [u8],
    is_bootleg: bool,
    sound_latch: u8,
    audio_irq: &'a mut bool,
    dac_val: &'a mut u8,
}

impl Mcs48Bus for FinalizrAudioBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom[usize::from(address) & 0x7FF]
    }

    fn read_external(&mut self, _address: u8, _at: u64) -> u8 {
        self.sound_latch
    }

    fn bus_input(&mut self, _at: u64) -> u8 {
        self.sound_latch
    }

    fn output(&mut self, port: u8, value: u8, _at: u64) {
        if port == 1 {
            *self.dac_val = value;
        } else if port == 2 && (value & 0x80) == 0 {
            *self.audio_irq = false;
        }
    }

    fn t1(&mut self, at: u64) -> bool {
        if self.is_bootleg {
            // Bootleg connects T1 to 192 kHz (CLKIN / 48) square wave; 15 crystal cycles per MCU
            // machine cycle -> toggles every 24 crystal cycles = 1.6 machine cycles.
            (((at * 5) / 8) & 1) != 0
        } else {
            true
        }
    }

    fn t1_falls(&mut self, from: u64, to: u64) -> u32 {
        if self.is_bootleg && to > from {
            ((to * 5) / 16).saturating_sub((from * 5) / 16) as u32
        } else {
            0
        }
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.audio_irq
    }
}

impl FinalizrDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let is_bootleg = rom_set.desc.shortname == "finalizrb";
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let audio_rom = load_region_padded(rom_set, "audiocpu", 0x800);
        let gfx_rom = load_region_padded(rom_set, "gfx1", 0x20000);
        let proms = load_region_padded(rom_set, "proms", 0x240);

        // Finalizer resistor network: {2200, 1000, 470, 220} with green bits 5 and 6 swapped.
        let mut palette = Palette::new(32);
        const RES: [f64; 4] = [2200.0, 1000.0, 470.0, 220.0];
        for i in 0..32 {
            let rg = proms[i];
            let bl = proms[i + 0x20];
            let r =
                combine_4bit_resistors(RES, rg & 1, (rg >> 1) & 1, (rg >> 2) & 1, (rg >> 3) & 1);
            let g = combine_4bit_resistors(
                RES,
                (rg >> 4) & 1,
                (rg >> 6) & 1,
                (rg >> 5) & 1,
                (rg >> 7) & 1,
            );
            let b =
                combine_4bit_resistors(RES, bl & 1, (bl >> 1) & 1, (bl >> 2) & 1, (bl >> 3) & 1);
            palette.set_rgb(i, r, g, b);
        }
        let mut char_lut = [0u8; 0x100];
        let mut sprite_lut = [0u8; 0x100];
        for i in 0..0x100 {
            char_lut[i] = (proms[0x40 + i] & 0x0F) | 0x10;
            sprite_lut[i] = proms[0x140 + i] & 0x0F;
        }

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            is_bootleg,
            main_rom,
            audio_rom,
            gfx_rom,
            palette,
            char_lut,
            sprite_lut,
            main_cpu: Konami1Cpu::new(true, 0x0000),
            audio_cpu: Mcs48Cpu::new(Mcs48Model::I8049),
            sn: Sn76489Stream::new(1_536_000),
            dac_dc: DcBlocker::new(),
            colorram: [[0; 0x400]; 2],
            videoram: [[0; 0x400]; 2],
            spriteram: [[0; 0x200]; 2],
            work_ram: [[0; 0x600]; 2],
            scroll: 0,
            charbank: 0,
            spriterambank: 0,
            flipscreen: false,
            nmi_enable: false,
            irq_enable: false,
            irq_hold: false,
            sound_latch: 0,
            audio_irq: false,
            dac_val: 0x80,
            mcu_cycle_acc: 0,
            audio_frac: 0.0,
            dac_buf: Vec::with_capacity(1024),
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn build_dips(&self, input: &FrameInput) -> (u8, u8, u8) {
        let mut dsw1_def = 0xFFu8;
        if self.config.free_play {
            dsw1_def &= 0xF0;
        }
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, dsw1_def);

        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let dsw2_def = 0x02 | 0x18 | diff; // 3 lives, upright, bonus 30K/150K, demo sounds on
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, dsw2_def);

        let mut dsw3 = 0xFFu8;
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dsw3 &= !0x04;
        }
        (dsw1, dsw2, dsw3)
    }

    fn draw_sprite_16x16(
        &mut self,
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        for py in 0..16usize {
            let my = sy + py as i32;
            if !(16..240).contains(&my) {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py };
            for px in 0..16usize {
                let mx = sx + px as i32;
                if !(0..288).contains(&mx) {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px };
                let pen = decode_4bpp_msb_16x16(&self.gfx_rom, code, src_x, src_y);
                if pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(self.sprite_lut[color * 16 + usize::from(pen)]);
                set_fb_pixel(
                    &mut self.fb,
                    mx as usize,
                    (my - 16) as usize,
                    self.palette.get(pal_idx),
                );
            }
        }
    }

    fn draw_sprite_8x8(
        &mut self,
        code: usize,
        color: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        for py in 0..8usize {
            let my = sy + py as i32;
            if !(16..240).contains(&my) {
                continue;
            }
            let src_y = if flipy { 7 - py } else { py };
            for px in 0..8usize {
                let mx = sx + px as i32;
                if !(0..288).contains(&mx) {
                    continue;
                }
                let src_x = if flipx { 7 - px } else { px };
                let pen = decode_4bpp_msb_8x8(&self.gfx_rom, code, src_x, src_y);
                if pen == 0 {
                    continue;
                }
                let pal_idx = usize::from(self.sprite_lut[color * 16 + usize::from(pen)]);
                set_fb_pixel(
                    &mut self.fb,
                    mx as usize,
                    (my - 16) as usize,
                    self.palette.get(pal_idx),
                );
            }
        }
    }

    fn render_frame(&mut self) {
        let flip = self.flipscreen;
        let bg_scroll = i32::from(self.scroll) - 40;
        let charbank_shift = usize::from(self.charbank) << 10;

        // 1. Scrolling BG tilemap (32x32, wraps mod 256).
        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            let tmy = my & 0xFF;
            let row_base = (tmy >> 3) << 5;
            for vx in 0..288usize {
                let mx = if flip { 287 - vx } else { vx };
                let tmx = (mx as i32 + bg_scroll).rem_euclid(256) as usize;
                let tile_idx = row_base | (tmx >> 3);
                let attr = self.colorram[0][tile_idx];
                let code = usize::from(self.videoram[0][tile_idx])
                    | (usize::from(attr & 0xC0) << 2)
                    | charbank_shift;
                let color = usize::from(attr & 0x0F);
                let fx = if (attr & 0x10) != 0 { 7 - (tmx & 7) } else { tmx & 7 };
                let fy = if (attr & 0x20) != 0 { 7 - (tmy & 7) } else { tmy & 7 };
                let pen = decode_4bpp_msb_8x8(&self.gfx_rom, code, fx, fy);
                let pal_idx = usize::from(self.char_lut[color * 16 + usize::from(pen)]);
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }

        // 2. Multi-size sprites (5 bytes per entry, active bank).
        let bank = usize::from(self.spriterambank & 1);
        for offs in (0..=(0x200 - 5)).step_by(5) {
            let b0 = self.spriteram[bank][offs];
            let b1 = self.spriteram[bank][offs + 1];
            let b2 = self.spriteram[bank][offs + 2];
            let b3 = self.spriteram[bank][offs + 3];
            let b4 = self.spriteram[bank][offs + 4];

            let mut sx = 41 + i32::from(b3) - (i32::from(b4 & 0x01) << 8);
            let mut sy = i32::from(b2);
            let mut flipx = (b4 & 0x20) != 0;
            let mut flipy = (b4 & 0x40) != 0;
            let mut code = usize::from(b0) | (usize::from(b1 & 0x0F) << 8);
            let color = usize::from(b1 >> 4);
            let size = b4 & 0x1C;

            if size >= 0x10 {
                // 32x32
                if flip {
                    sx = 256 - sx;
                    sy = 224 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                self.draw_sprite_16x16(
                    code,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx + 16 } else { sx },
                    if flipy { sy + 16 } else { sy },
                );
                self.draw_sprite_16x16(
                    code + 1,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx } else { sx + 16 },
                    if flipy { sy + 16 } else { sy },
                );
                self.draw_sprite_16x16(
                    code + 2,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx + 16 } else { sx },
                    if flipy { sy } else { sy + 16 },
                );
                self.draw_sprite_16x16(
                    code + 3,
                    color,
                    flipx,
                    flipy,
                    if flipx { sx } else { sx + 16 },
                    if flipy { sy } else { sy + 16 },
                );
            } else {
                if flip {
                    sx = (if (size & 0x08) != 0 { 280 } else { 272 }) - sx;
                    sy = (if (size & 0x04) != 0 { 248 } else { 240 }) - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }
                if size == 0x00 {
                    self.draw_sprite_16x16(code, color, flipx, flipy, sx, sy);
                } else {
                    code = ((code & 0x3FF) << 2) | ((code & 0xC00) >> 10);
                    match size {
                        0x04 => {
                            // 16x8
                            self.draw_sprite_8x8(
                                code & !1,
                                color,
                                flipx,
                                flipy,
                                if flipx { sx + 8 } else { sx },
                                sy,
                            );
                            self.draw_sprite_8x8(
                                code | 1,
                                color,
                                flipx,
                                flipy,
                                if flipx { sx } else { sx + 8 },
                                sy,
                            );
                        }
                        0x08 => {
                            // 8x16
                            self.draw_sprite_8x8(
                                code & !2,
                                color,
                                flipx,
                                flipy,
                                sx,
                                if flipy { sy + 8 } else { sy },
                            );
                            self.draw_sprite_8x8(
                                code | 2,
                                color,
                                flipx,
                                flipy,
                                sx,
                                if flipy { sy } else { sy + 8 },
                            );
                        }
                        0x0C => {
                            // 8x8
                            self.draw_sprite_8x8(code, color, flipx, flipy, sx, sy);
                        }
                        _ => {}
                    }
                }
            }
        }

        // 3. Fixed top status region FG tilemap (40 pixels along x = 0..40, or 248..288 flipped).
        let (x_start, x_end) = if flip { (248usize, 288usize) } else { (0usize, 40usize) };
        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            let tmy = my & 0xFF;
            let row_base = (tmy >> 3) << 5;
            for vx in x_start..x_end {
                let mx = if flip { 287 - vx } else { vx };
                let tmx = mx & 0xFF;
                let tile_idx = row_base | (tmx >> 3);
                let attr = self.colorram[1][tile_idx];
                let code =
                    usize::from(self.videoram[1][tile_idx]) | (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let fx = if (attr & 0x10) != 0 { 7 - (tmx & 7) } else { tmx & 7 };
                let fy = if (attr & 0x20) != 0 { 7 - (tmy & 7) } else { tmy & 7 };
                let pen = decode_4bpp_msb_8x8(&self.gfx_rom, code, fx, fy);
                let pal_idx = usize::from(self.char_lut[color * 16 + usize::from(pen)]);
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }
    }
}

impl ArcadeDriver for FinalizrDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.is_bootleg {
            "Konami-1 (MC6809E) @ 1.536 MHz, I8749 @ 9.216 MHz + DAC, SN76489A, 288x224".to_string()
        } else {
            "Konami-1 (MC6809E) @ 1.536 MHz, M58715 @ 6.144 MHz + DAC, SN76489A, 288x224"
                .to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (dsw1, dsw2, dsw3) = self.build_dips(input);
        let p1 = pack_konami_player(input, 0, 2);
        let p2 = pack_konami_player(input, 1, 2);
        let system_base = pack_konami_system(input);

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }
        self.dac_buf.clear();

        let cycles_per_line = scale_cycles(96, self.config.cpu_speed_percent);
        let frame_cpu_cycles = u64::from(cycles_per_line) * 264;
        let mcu_mcycles_per_sec: u64 = if self.is_bootleg { 614_400 } else { 409_600 };
        let sr = u64::from(DEFAULT_SAMPLE_RATE);

        let mut frame_cycles_done = 0u64;
        let mut samples_emitted = 0usize;

        for line in 0u16..264 {
            if line == 240 && self.irq_enable {
                self.irq_hold = true;
                self.main_cpu.set_irq(true);
            } else if (line % 32) == 0 && self.nmi_enable {
                self.main_cpu.set_nmi(true);
                self.main_cpu.set_nmi(false);
            }

            let in_vblank = !(16..240).contains(&line);
            let mut bus = FinalizrMainBus {
                main_rom: &self.main_rom,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                spriteram: &mut self.spriteram,
                work_ram: &mut self.work_ram,
                scroll: &mut self.scroll,
                charbank: &mut self.charbank,
                spriterambank: &mut self.spriterambank,
                flipscreen: &mut self.flipscreen,
                nmi_enable: &mut self.nmi_enable,
                irq_enable: &mut self.irq_enable,
                sound_latch: &mut self.sound_latch,
                audio_irq: &mut self.audio_irq,
                sn: &mut self.sn,
                frame_cycles_done,
                frame_cpu_cycles,
                in_vblank,
                p1,
                p2,
                system_base,
                dsw1,
                dsw2,
                dsw3,
            };
            let mut dummy_firq = false;
            let done = run_m6809_hold(
                &mut self.main_cpu,
                &mut bus,
                &mut self.irq_hold,
                &mut dummy_firq,
                cycles_per_line,
            );
            frame_cycles_done = frame_cycles_done.saturating_add(u64::from(done));

            let target_samples = ((usize::from(line) + 1) * sample_count) / 264;
            while samples_emitted < target_samples {
                self.mcu_cycle_acc += mcu_mcycles_per_sec;
                let mcu_step = self.mcu_cycle_acc / sr;
                self.mcu_cycle_acc %= sr;
                if mcu_step > 0 {
                    let target = self.audio_cpu.cycles().saturating_add(mcu_step);
                    let mut abus = FinalizrAudioBus {
                        rom: &self.audio_rom,
                        is_bootleg: self.is_bootleg,
                        sound_latch: self.sound_latch,
                        audio_irq: &mut self.audio_irq,
                        dac_val: &mut self.dac_val,
                    };
                    self.audio_cpu.run(&mut abus, target);
                }
                if render_audio {
                    let centered = (f32::from(self.dac_val) - 128.0) * route(0.325, DAC) as f32;
                    let ac = self.dac_dc.step(centered);
                    self.dac_buf.push(ac.clamp(-32767.0, 32767.0) as i16);
                }
                samples_emitted += 1;
            }
        }

        self.sn.finish_frame_exact(25_344, &mut self.mixer, route(0.75, SN76489), render_audio);
        if render_audio {
            self.mixer.mix_mono(&self.dac_buf, 256);
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.audio_cpu.reset();
        self.sn.reset();
        self.dac_dc.reset();
        self.colorram = [[0; 0x400]; 2];
        self.videoram = [[0; 0x400]; 2];
        self.spriteram = [[0; 0x200]; 2];
        self.work_ram = [[0; 0x600]; 2];
        self.scroll = 0;
        self.charbank = 0;
        self.spriterambank = 0;
        self.flipscreen = false;
        self.nmi_enable = false;
        self.irq_enable = false;
        self.irq_hold = false;
        self.sound_latch = 0;
        self.audio_irq = false;
        self.dac_val = 0x80;
        self.mcu_cycle_acc = 0;
        self.audio_frac = 0.0;
        self.dac_buf.clear();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut bus = FinalizrMainBus {
            main_rom: &self.main_rom,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            spriteram: &mut self.spriteram,
            work_ram: &mut self.work_ram,
            scroll: &mut self.scroll,
            charbank: &mut self.charbank,
            spriterambank: &mut self.spriterambank,
            flipscreen: &mut self.flipscreen,
            nmi_enable: &mut self.nmi_enable,
            irq_enable: &mut self.irq_enable,
            sound_latch: &mut self.sound_latch,
            audio_irq: &mut self.audio_irq,
            sn: &mut self.sn,
            frame_cycles_done: 0,
            frame_cpu_cycles: 25_344,
            in_vblank: false,
            p1: 0xFF,
            p2: 0xFF,
            system_base: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xFF,
        };
        self.main_cpu.reset(&mut bus);
        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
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
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"FNLZ", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.sn.state(io);
            self.dac_dc.state(io);
            self.colorram[0].state(io);
            self.colorram[1].state(io);
            self.videoram[0].state(io);
            self.videoram[1].state(io);
            self.spriteram[0].state(io);
            self.spriteram[1].state(io);
            self.work_ram[0].state(io);
            self.work_ram[1].state(io);
            self.scroll.state(io);
            self.charbank.state(io);
            self.spriterambank.state(io);
            self.flipscreen.state(io);
            self.nmi_enable.state(io);
            self.irq_enable.state(io);
            self.irq_hold.state(io);
            self.sound_latch.state(io);
            self.audio_irq.state(io);
            self.dac_val.state(io);
            self.mcu_cycle_acc.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram[0])
    }
}

fn create_finalizr(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(FinalizrDriver::new(rom_set, config)))
}

// ===========================================================================
// 4. IRON HORSE / DAI RESSYA GOUTOU / FAR WEST (`ironhors`, `ironhorsh`, `dairesya`, `farwest`)
// ===========================================================================

struct IronhorsDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    is_farwest: bool,
    swap_btn3: bool,
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    gfx_rom: Vec<u8>,
    fw_tiles_rom: Vec<u8>,
    fw_sprites_rom: Vec<u8>,
    palette: Palette,
    char_lut: [u8; 0x100],
    sprite_lut: [u8; 0x100],

    main_cpu: Konami1Cpu,
    sound_cpu: Z80Cpu,
    ym: Ym2203LocalRunner,
    ym_clock_pos: u64,

    // Low RAM ($0000-$00FF): contains charbank ($03), int_enable ($04), scroll ($20-$3F) on ironhors.
    low_ram: [u8; 0x100],
    colorram: [u8; 0x400],
    videoram: [u8; 0x400],
    // $2800-$3FFF (6 KiB): on ironhors, $3000-$30FF = spriteram[1], $3800-$38FF = spriteram[0];
    // on farwest, $31DB-$31FA = scroll[0..32].
    high_ram: [u8; 0x1800],
    // Far West extra sprite RAM at $1C00-$1DFF (spriteram[1]) and $1E00-$1EFF (spriteram[0]).
    fw_spriteram1: [u8; 0x200],
    fw_spriteram0: [u8; 0x100],
    sound_ram: [u8; 0x400],

    interrupt_enable: u8,
    charbank: u8,
    spriterambank: u8,
    palettebank: u8,
    flipscreen: bool,
    firq_hold: bool,
    sound_latch: u8,
    sound_irq: bool,
    frame_number: u64,

    audio_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct IronhorsMainBus<'a> {
    is_farwest: bool,
    main_rom: &'a [u8],
    low_ram: &'a mut [u8; 0x100],
    colorram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    high_ram: &'a mut [u8; 0x1800],
    fw_spriteram1: &'a mut [u8; 0x200],
    fw_spriteram0: &'a mut [u8; 0x100],
    interrupt_enable: &'a mut u8,
    charbank: &'a mut u8,
    spriterambank: &'a mut u8,
    palettebank: &'a mut u8,
    flipscreen: &'a mut bool,
    sound_latch: &'a mut u8,
    sound_irq: &'a mut bool,
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for IronhorsMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if self.is_farwest {
            return match addr {
                0x0000..=0x0002 | 0x0005..=0x001F | 0x0040..=0x00FF => {
                    self.low_ram[usize::from(addr)]
                }
                0x0A00 | 0x0B01 => self.dsw2,
                0x0B00 => self.dsw1,
                0x0B02 => self.p1,
                0x0B03 => self.system,
                0x1A00 => *self.interrupt_enable,
                0x1A01 => *self.charbank | (*self.spriterambank << 3),
                0x1C00..=0x1DFF => self.fw_spriteram1[usize::from(addr - 0x1C00)],
                0x1E00..=0x1EFF => self.fw_spriteram0[usize::from(addr - 0x1E00)],
                0x2000..=0x23FF => self.colorram[usize::from(addr - 0x2000)],
                0x2400..=0x27FF => self.videoram[usize::from(addr - 0x2400)],
                0x2800..=0x3FFF => self.high_ram[usize::from(addr - 0x2800)],
                a if a <= 0x1BFF || a >= 0x4000 => {
                    self.main_rom.get(usize::from(a)).copied().unwrap_or(0xFF)
                }
                _ => 0xFF,
            };
        }

        match addr {
            0x0000..=0x00DF => self.low_ram[usize::from(addr)],
            0x0900 => self.dsw3,
            0x0A00 => self.dsw2,
            0x0B00 => self.dsw1,
            0x0B01 => self.p2,
            0x0B02 => self.p1,
            0x0B03 => self.system,
            0x2000..=0x23FF => self.colorram[usize::from(addr - 0x2000)],
            0x2400..=0x27FF => self.videoram[usize::from(addr - 0x2400)],
            0x2800..=0x3FFF => self.high_ram[usize::from(addr - 0x2800)],
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        if self.is_farwest {
            match addr {
                0x0000..=0x0002 | 0x0005..=0x001F | 0x0040..=0x00FF => {
                    self.low_ram[usize::from(addr)] = val;
                }
                0x0800 => *self.sound_latch = val,
                0x0900 | 0x1800 => *self.sound_irq = true,
                0x0B00 => *self.flipscreen = (val & 0x08) == 0,
                0x1A00 => *self.interrupt_enable = val,
                0x1A01 => {
                    *self.charbank = val & 0x03;
                    *self.spriterambank = (val >> 3) & 0x01;
                }
                0x1A02 => *self.palettebank = val & 0x07,
                0x1C00..=0x1DFF => self.fw_spriteram1[usize::from(addr - 0x1C00)] = val,
                0x1E00..=0x1EFF => self.fw_spriteram0[usize::from(addr - 0x1E00)] = val,
                0x2000..=0x23FF => self.colorram[usize::from(addr - 0x2000)] = val,
                0x2400..=0x27FF => self.videoram[usize::from(addr - 0x2400)] = val,
                0x2800..=0x3FFF => self.high_ram[usize::from(addr - 0x2800)] = val,
                _ => {}
            }
            return;
        }

        match addr {
            0x0000..=0x00DF => {
                self.low_ram[usize::from(addr)] = val;
                if addr == 0x0003 {
                    *self.charbank = val & 0x03;
                    *self.spriterambank = (val >> 3) & 0x01;
                } else if addr == 0x0004 {
                    *self.interrupt_enable = val;
                }
            }
            0x0800 => *self.sound_latch = val,
            0x0900 => *self.sound_irq = true,
            0x0A00 => *self.palettebank = val & 0x07,
            0x0B00 => *self.flipscreen = (val & 0x08) == 0,
            0x2000..=0x23FF => self.colorram[usize::from(addr - 0x2000)] = val,
            0x2400..=0x27FF => self.videoram[usize::from(addr - 0x2400)] = val,
            0x2800..=0x3FFF => self.high_ram[usize::from(addr - 0x2800)] = val,
            _ => {}
        }
    }
}

struct IronhorsSoundBus<'a> {
    is_farwest: bool,
    sound_rom: &'a [u8],
    sound_ram: &'a mut [u8; 0x400],
    ym: &'a mut Ym2203LocalRunner,
    ym_clock_pos: &'a mut u64,
    sound_latch: u8,
    sound_irq: &'a mut bool,
    render_audio: bool,
}

impl IronhorsSoundBus<'_> {
    #[inline]
    fn catch_up_ym(&mut self, at: u64) {
        if at > *self.ym_clock_pos {
            self.ym.advance_clocks(at - *self.ym_clock_pos, self.render_audio);
            *self.ym_clock_pos = at;
        }
    }
}

impl Z80Bus for IronhorsSoundBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.sound_ram[usize::from(address - 0x4000)],
            0x8000 if !self.is_farwest => self.sound_latch,
            0x8000..=0x8001 if self.is_farwest => {
                self.catch_up_ym(at);
                self.ym.chip.set_port_b(self.sound_latch);
                self.ym.chip.read_port((address & 1) as u8)
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000..=0x43FF => self.sound_ram[usize::from(address - 0x4000)] = value,
            0x8000..=0x8001 if self.is_farwest => {
                self.catch_up_ym(at);
                self.ym.chip.write_port((address & 1) as u8, value);
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        if !self.is_farwest && (port & 0xFE) == 0 {
            self.catch_up_ym(at);
            self.ym.chip.read_port((port & 1) as u8)
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if !self.is_farwest && (port & 0xFE) == 0 {
            self.catch_up_ym(at);
            self.ym.chip.write_port((port & 1) as u8, value);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.sound_irq
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.sound_irq = false;
        0xFF
    }
}

impl IronhorsDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let is_farwest = rom_set.desc.shortname == "farwest";
        let swap_btn3 = rom_set.desc.shortname != "dairesya";
        let main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        let sound_rom = load_region_padded(rom_set, "soundcpu", 0x4000);
        let (gfx_rom, fw_tiles_rom, fw_sprites_rom) = if is_farwest {
            (
                Vec::new(),
                load_region_padded(rom_set, "tiles", 0x10000),
                load_region_padded(rom_set, "sprites", 0x10000),
            )
        } else {
            (load_region_padded(rom_set, "gfx", 0x20000), Vec::new(), Vec::new())
        };
        let proms = load_region_padded(rom_set, "proms", 0x500);

        // 3-PROM RGB444 palette with Konami {2000, 1000, 470, 220} resistor weights.
        let mut palette = Palette::new(256);
        const RES: [f64; 4] = [2000.0, 1000.0, 470.0, 220.0];
        for i in 0..256 {
            let pr = proms[i];
            let pg = proms[0x100 + i];
            let pb = proms[0x200 + i];
            let r =
                combine_4bit_resistors(RES, pr & 1, (pr >> 1) & 1, (pr >> 2) & 1, (pr >> 3) & 1);
            let g =
                combine_4bit_resistors(RES, pg & 1, (pg >> 1) & 1, (pg >> 2) & 1, (pg >> 3) & 1);
            let b =
                combine_4bit_resistors(RES, pb & 1, (pb >> 1) & 1, (pb >> 2) & 1, (pb >> 3) & 1);
            palette.set_rgb(i, r, g, b);
        }
        let mut char_lut = [0u8; 0x100];
        let mut sprite_lut = [0u8; 0x100];
        for i in 0..0x100 {
            char_lut[i] = proms[0x300 + i] & 0x0F;
            sprite_lut[i] = proms[0x400 + i] & 0x0F;
        }

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            is_farwest,
            swap_btn3,
            main_rom,
            sound_rom,
            gfx_rom,
            fw_tiles_rom,
            fw_sprites_rom,
            palette,
            char_lut,
            sprite_lut,
            main_cpu: Konami1Cpu::new(false, 0x0000),
            sound_cpu: crate::z80::power_on(),
            // What the resistors of MAME's `ironhors.cpp` leave of the FM and the SSG, times its 5.
            ym: Ym2203LocalRunner::new((1.25, 2.40)),
            ym_clock_pos: 0,
            low_ram: [0; 0x100],
            colorram: [0; 0x400],
            videoram: [0; 0x400],
            high_ram: [0; 0x1800],
            fw_spriteram1: [0; 0x200],
            fw_spriteram0: [0; 0x100],
            sound_ram: [0; 0x400],
            interrupt_enable: 0,
            charbank: 0,
            spriterambank: 0,
            palettebank: 0,
            flipscreen: false,
            firq_hold: false,
            sound_latch: 0,
            sound_irq: false,
            frame_number: 0,
            audio_frac: 0.0,
            fb: Framebuffer::new(240, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn build_dips(&self, input: &FrameInput) -> (u8, u8, u8) {
        let mut dsw1_def = 0xFFu8;
        if self.config.free_play {
            dsw1_def &= 0xF0;
        }
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, dsw1_def);

        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        let dsw2_def = 0x02 | 0x18 | diff; // 3 lives, upright, bonus 30K/70K+, demo sounds on
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, dsw2_def);
        // DSW3 bit 0 = 0 is Flip Screen OFF!
        let dsw3 = 0xFEu8;
        (dsw1, dsw2, dsw3)
    }

    #[inline]
    fn decode_fw_tile(&self, code: usize, x: usize, y: usize) -> u8 {
        // farwest_charlayout: planes {0, 2, 4, 6}, xoffset {3*8+1, 3*8+0, 0*8+1, 0*8+0, ...}
        const BYTE_COL: [usize; 8] = [3, 3, 0, 0, 1, 1, 2, 2];
        let base = (code & 0x7FF) * 32 + y * 4 + BYTE_COL[x];
        let b = self.fw_tiles_rom[base];
        if (x & 1) == 0 {
            // odd bit offset (+1): bits 6, 4, 2, 0
            (((b >> 6) & 1) << 3) | (((b >> 4) & 1) << 2) | (((b >> 2) & 1) << 1) | (b & 1)
        } else {
            // even bit offset (+0): bits 7, 5, 3, 1
            (((b >> 7) & 1) << 3) | (((b >> 5) & 1) << 2) | (((b >> 3) & 1) << 1) | ((b >> 1) & 1)
        }
    }

    fn draw_sprite_16x16(
        &mut self,
        code: usize,
        color_sub: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let bank_base = usize::from(self.palettebank & 7) << 5;
        for py in 0..16usize {
            let my = sy + py as i32;
            if !(16..240).contains(&my) {
                continue;
            }
            let src_y = if flipy { 15 - py } else { py };
            for px in 0..16usize {
                let mx = sx + px as i32;
                if !(8..248).contains(&mx) {
                    continue;
                }
                let src_x = if flipx { 15 - px } else { px };
                let pen = if self.is_farwest {
                    decode_4plane_16x16(&self.fw_sprites_rom, code, src_x, src_y)
                } else {
                    decode_4bpp_msb_16x16(&self.gfx_rom, code, src_x, src_y)
                };
                if pen == 0 {
                    continue;
                }
                let pal_idx =
                    bank_base | usize::from(self.sprite_lut[color_sub * 16 + usize::from(pen)]);
                set_fb_pixel(
                    &mut self.fb,
                    (mx - 8) as usize,
                    (my - 16) as usize,
                    self.palette.get(pal_idx),
                );
            }
        }
    }

    fn draw_sprite_8x8(
        &mut self,
        code: usize,
        color_sub: usize,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
    ) {
        let bank_base = usize::from(self.palettebank & 7) << 5;
        for py in 0..8usize {
            let my = sy + py as i32;
            if !(16..240).contains(&my) {
                continue;
            }
            let src_y = if flipy { 7 - py } else { py };
            for px in 0..8usize {
                let mx = sx + px as i32;
                if !(8..248).contains(&mx) {
                    continue;
                }
                let src_x = if flipx { 7 - px } else { px };
                let pen = if self.is_farwest {
                    decode_4plane_8x8(&self.fw_sprites_rom, code, src_x, src_y)
                } else {
                    decode_4bpp_msb_8x8(&self.gfx_rom, code, src_x, src_y)
                };
                if pen == 0 {
                    continue;
                }
                let pal_idx =
                    bank_base | usize::from(self.sprite_lut[color_sub * 16 + usize::from(pen)]);
                set_fb_pixel(
                    &mut self.fb,
                    (mx - 8) as usize,
                    (my - 16) as usize,
                    self.palette.get(pal_idx),
                );
            }
        }
    }

    fn render_frame(&mut self) {
        let flip = !self.is_farwest && self.flipscreen;
        let bank_base = (usize::from(self.palettebank & 7) << 5) | 0x10;
        let charbank_shift = usize::from(self.charbank & 3) << 10;

        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            let row = my >> 3;
            let scroll_x = if self.is_farwest {
                usize::from(self.high_ram[0x9DB + row])
            } else {
                usize::from(self.low_ram[0x20 + row])
            };
            let row_base = row << 5;
            let local_y = my & 7;

            for vx in 0..240usize {
                let mx = if flip { 255 - (vx + 8) } else { vx + 8 };
                let tmx = (mx + scroll_x) & 0xFF;
                let tile_idx = row_base | (tmx >> 3);
                let attr = self.colorram[tile_idx];
                let code = usize::from(self.videoram[tile_idx])
                    + (usize::from(attr & 0x40) << 2)
                    + (usize::from(attr & 0x20) << 4)
                    + charbank_shift;
                let color_sub = usize::from(attr & 0x0F);
                let (fx, fy) = if self.is_farwest {
                    (tmx & 7, local_y)
                } else {
                    (
                        if (attr & 0x10) != 0 { 7 - (tmx & 7) } else { tmx & 7 },
                        if (attr & 0x20) != 0 { 7 - local_y } else { local_y },
                    )
                };
                let pen = if self.is_farwest {
                    self.decode_fw_tile(code, fx, fy)
                } else {
                    decode_4bpp_msb_8x8(&self.gfx_rom, code, fx, fy)
                };
                let pal_idx =
                    bank_base | usize::from(self.char_lut[color_sub * 16 + usize::from(pen)]);
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }

        if self.is_farwest {
            for offs in (0..0x100usize).step_by(4) {
                let s0 = self.fw_spriteram1[offs];
                let s1 = self.fw_spriteram1[offs + 1];
                let s2 = self.fw_spriteram1[offs + 2];
                let s3 = self.fw_spriteram1[offs + 3];
                let a0 = self.fw_spriteram0[offs];

                let sx = i32::from(s2);
                let mut sy = 240 - i32::from(s1);
                let flipx = (s3 & 0x20) != 0;
                let flipy = (s3 & 0x40) != 0;
                let code = (usize::from(s0) << 2)
                    + (usize::from(a0 & 0x03) << 10)
                    + (usize::from(a0 & 0x0C) >> 2);
                let color_sub = usize::from(a0 >> 4);

                match s3 & 0x0C {
                    0x00 => self.draw_sprite_16x16(code / 4, color_sub, flipx, flipy, sx, sy),
                    0x04 => {
                        if self.flipscreen {
                            sy += 8;
                        }
                        self.draw_sprite_8x8(
                            code & !1,
                            color_sub,
                            flipx,
                            flipy,
                            if flipx { sx + 8 } else { sx },
                            sy,
                        );
                        self.draw_sprite_8x8(
                            code | 1,
                            color_sub,
                            flipx,
                            flipy,
                            if flipx { sx } else { sx + 8 },
                            sy,
                        );
                    }
                    0x08 => {
                        self.draw_sprite_8x8(
                            code & !2,
                            color_sub,
                            flipx,
                            flipy,
                            sx,
                            if flipy { sy + 8 } else { sy },
                        );
                        self.draw_sprite_8x8(
                            code | 2,
                            color_sub,
                            flipx,
                            flipy,
                            sx,
                            if flipy { sy } else { sy + 8 },
                        );
                    }
                    0x0C => self.draw_sprite_8x8(code, color_sub, flipx, flipy, sx, sy),
                    _ => {}
                }
            }
            return;
        }

        // Standard Iron Horse sprites: spriteram[1] at $3000 ($800 in high_ram),
        // spriteram[0] at $3800 ($1000 in high_ram).
        let sr_off = if self.spriterambank != 0 { 0x1000 } else { 0x800 };
        let end = 256 - (256 % 5);
        for offs in (0..end).step_by(5) {
            let b0 = self.high_ram[sr_off + offs];
            let b1 = self.high_ram[sr_off + offs + 1];
            let b2 = self.high_ram[sr_off + offs + 2];
            let b3 = self.high_ram[sr_off + offs + 3];
            let b4 = self.high_ram[sr_off + offs + 4];

            let mut sx = i32::from(b3);
            let mut sy = i32::from(b2);
            let mut flipx = (b4 & 0x20) != 0;
            let mut flipy = (b4 & 0x40) != 0;
            let code = (usize::from(b0) << 2)
                + (usize::from(b1 & 0x03) << 10)
                + (usize::from(b1 & 0x0C) >> 2);
            let color_sub = usize::from(b1 >> 4);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }

            match b4 & 0x0C {
                0x00 => self.draw_sprite_16x16(code / 4, color_sub, flipx, flipy, sx, sy),
                0x04 => {
                    if flip {
                        sy += 8;
                    }
                    self.draw_sprite_8x8(
                        code & !1,
                        color_sub,
                        flipx,
                        flipy,
                        if flipx { sx + 8 } else { sx },
                        sy,
                    );
                    self.draw_sprite_8x8(
                        code | 1,
                        color_sub,
                        flipx,
                        flipy,
                        if flipx { sx } else { sx + 8 },
                        sy,
                    );
                }
                0x08 => {
                    self.draw_sprite_8x8(
                        code & !2,
                        color_sub,
                        flipx,
                        flipy,
                        sx,
                        if flipy { sy + 8 } else { sy },
                    );
                    self.draw_sprite_8x8(
                        code | 2,
                        color_sub,
                        flipx,
                        flipy,
                        sx,
                        if flipy { sy } else { sy + 8 },
                    );
                }
                0x0C => self.draw_sprite_8x8(code, color_sub, flipx, flipy, sx, sy),
                _ => {}
            }
        }
    }
}

impl ArcadeDriver for IronhorsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 1.536 MHz, Z80 @ 3.072 MHz, YM2203 @ 3.072 MHz, 240x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (dsw1, dsw2, dsw3) = self.build_dips(input);
        let mut p1 = pack_konami_player(input, 0, 3);
        let mut p2 = pack_konami_player(input, 1, 3);
        if self.swap_btn3 {
            // ironhors / ironhorsh / farwest swap button 3 between P1 and P2 ports.
            let p1_b3 = (p1 & 0x40) != 0;
            let p2_b3 = (p2 & 0x40) != 0;
            p1 = (p1 & !0x40) | if p2_b3 { 0x40 } else { 0 };
            p2 = (p2 & !0x40) | if p1_b3 { 0x40 } else { 0 };
        }
        let system = pack_konami_system(input);

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }
        self.ym.begin_frame();

        let main_cycles_per_line = scale_cycles(96, self.config.cpu_speed_percent);
        const SOUND_CYCLES_PER_LINE: u64 = 192;

        for line in 0u16..264 {
            if self.is_farwest {
                if (line & 1) == 1 {
                    if (self.interrupt_enable & 4) != 0 {
                        self.firq_hold = true;
                        self.main_cpu.set_firq(true);
                    }
                } else if (self.interrupt_enable & 1) != 0 {
                    self.main_cpu.set_nmi(true);
                    self.main_cpu.set_nmi(false);
                }
            } else if line == 240 && (self.frame_number & 1) == 0 {
                if (self.interrupt_enable & 4) != 0 {
                    self.firq_hold = true;
                    self.main_cpu.set_firq(true);
                }
            } else if ((line + 16) % 64) == 0 && (self.interrupt_enable & 1) != 0 {
                self.main_cpu.set_nmi(true);
                self.main_cpu.set_nmi(false);
            }

            let mut main_bus = IronhorsMainBus {
                is_farwest: self.is_farwest,
                main_rom: &self.main_rom,
                low_ram: &mut self.low_ram,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                high_ram: &mut self.high_ram,
                fw_spriteram1: &mut self.fw_spriteram1,
                fw_spriteram0: &mut self.fw_spriteram0,
                interrupt_enable: &mut self.interrupt_enable,
                charbank: &mut self.charbank,
                spriterambank: &mut self.spriterambank,
                palettebank: &mut self.palettebank,
                flipscreen: &mut self.flipscreen,
                sound_latch: &mut self.sound_latch,
                sound_irq: &mut self.sound_irq,
                p1,
                p2,
                system,
                dsw1,
                dsw2,
                dsw3,
            };
            let mut dummy_irq = false;
            run_m6809_hold(
                &mut self.main_cpu,
                &mut main_bus,
                &mut dummy_irq,
                &mut self.firq_hold,
                main_cycles_per_line,
            );

            let snd_target = self.sound_cpu.cycles().saturating_add(SOUND_CYCLES_PER_LINE);
            let mut snd_bus = IronhorsSoundBus {
                is_farwest: self.is_farwest,
                sound_rom: &self.sound_rom,
                sound_ram: &mut self.sound_ram,
                ym: &mut self.ym,
                ym_clock_pos: &mut self.ym_clock_pos,
                sound_latch: self.sound_latch,
                sound_irq: &mut self.sound_irq,
                render_audio,
            };
            self.sound_cpu.run(&mut snd_bus, snd_target);
            let z80_now = self.sound_cpu.cycles();
            if z80_now > self.ym_clock_pos {
                self.ym.advance_clocks(z80_now - self.ym_clock_pos, render_audio);
                self.ym_clock_pos = z80_now;
            }
        }

        self.frame_number = self.frame_number.wrapping_add(1);
        if render_audio {
            self.ym.mix_into(&mut self.mixer, DOUBLE);
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.sound_cpu.reset();
        self.ym.reset();
        self.ym_clock_pos = self.sound_cpu.cycles();
        self.low_ram.fill(0);
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.high_ram.fill(0);
        self.fw_spriteram1.fill(0);
        self.fw_spriteram0.fill(0);
        self.sound_ram.fill(0);
        self.interrupt_enable = 0;
        self.charbank = 0;
        self.spriterambank = 0;
        self.palettebank = 0;
        self.flipscreen = false;
        self.firq_hold = false;
        self.sound_latch = 0;
        self.sound_irq = false;
        self.frame_number = 0;
        self.audio_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut bus = IronhorsMainBus {
            is_farwest: self.is_farwest,
            main_rom: &self.main_rom,
            low_ram: &mut self.low_ram,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            high_ram: &mut self.high_ram,
            fw_spriteram1: &mut self.fw_spriteram1,
            fw_spriteram0: &mut self.fw_spriteram0,
            interrupt_enable: &mut self.interrupt_enable,
            charbank: &mut self.charbank,
            spriterambank: &mut self.spriterambank,
            palettebank: &mut self.palettebank,
            flipscreen: &mut self.flipscreen,
            sound_latch: &mut self.sound_latch,
            sound_irq: &mut self.sound_irq,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5A,
            dsw3: 0xFE,
        };
        self.main_cpu.reset(&mut bus);
        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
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
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IRNH", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            self.ym.state(io);
            self.ym_clock_pos.state(io);
            self.low_ram.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.high_ram.state(io);
            self.fw_spriteram1.state(io);
            self.fw_spriteram0.state(io);
            self.sound_ram.state(io);
            self.interrupt_enable.state(io);
            self.charbank.state(io);
            self.spriterambank.state(io);
            self.palettebank.state(io);
            self.flipscreen.state(io);
            self.firq_hold.state(io);
            self.sound_latch.state(io);
            self.sound_irq.state(io);
            self.frame_number.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.high_ram)
    }
}

fn create_ironhors(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(IronhorsDriver::new(rom_set, config)))
}

// ===========================================================================
// 5. SCOOTER SHOOTER (`scotrsht`)
// ===========================================================================

struct ScotrshtDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    tiles_rom: Vec<u8>,
    sprites_rom: Vec<u8>,
    palette: Palette,
    char_lut: [u8; 0x100],
    sprite_lut: [u8; 0x100],

    main_cpu: Konami1Cpu,
    audio_cpu: Z80Cpu,
    ym: Ym2203LocalRunner,
    ym_clock_pos: u64,

    colorram: [u8; 0x800],
    videoram: [u8; 0x800],
    // $1000-$10BF = spriteram, $10C0-$1FFF = work RAM.
    ram: [u8; 0x1000],
    scroll: [u8; 0x20],
    audio_ram: [u8; 0x400],

    irq_enable: bool,
    irq_hold: bool,
    flipscreen: bool,
    charbank: u8,
    palette_bank: u8,
    sound_latch: u8,
    sound_latch_pending: bool,

    audio_frac: f64,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct ScotrshtMainBus<'a> {
    main_rom: &'a [u8],
    colorram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x800],
    ram: &'a mut [u8; 0x1000],
    scroll: &'a mut [u8; 0x20],
    irq_enable: &'a mut bool,
    flipscreen: &'a mut bool,
    charbank: &'a mut u8,
    palette_bank: &'a mut u8,
    sound_latch: &'a mut u8,
    sound_latch_pending: &'a mut bool,
    p1: u8,
    p2: u8,
    system: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl M6809Bus for ScotrshtMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.colorram[usize::from(addr)],
            0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)],
            0x1000..=0x1FFF => self.ram[usize::from(addr - 0x1000)],
            0x2000..=0x201F => self.scroll[usize::from(addr - 0x2000)],
            0x3100 => self.dsw2,
            0x3200 => self.dsw3,
            0x3300 => self.system,
            0x3301 => self.p1,
            0x3302 => self.p2,
            0x3303 => self.dsw1,
            0x4000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.colorram[usize::from(addr)] = val,
            0x0800..=0x0FFF => self.videoram[usize::from(addr - 0x0800)] = val,
            0x1000..=0x1FFF => self.ram[usize::from(addr - 0x1000)] = val,
            0x2000..=0x201F => self.scroll[usize::from(addr - 0x2000)] = val,
            0x2043 => *self.charbank = val & 0x01,
            0x2044 => {
                *self.irq_enable = (val & 0x02) != 0;
                *self.flipscreen = (val & 0x08) != 0;
            }
            0x3000 => *self.palette_bank = (val & 0x70) >> 4,
            0x3100 => {
                *self.sound_latch = val;
                *self.sound_latch_pending = true;
            }
            _ => {}
        }
    }
}

struct ScotrshtSoundBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    ym: &'a mut Ym2203LocalRunner,
    ym_clock_pos: &'a mut u64,
    sound_latch: u8,
    sound_latch_pending: &'a mut bool,
    render_audio: bool,
}

impl ScotrshtSoundBus<'_> {
    #[inline]
    fn catch_up_ym(&mut self, at: u64) {
        if at > *self.ym_clock_pos {
            self.ym.advance_clocks(at - *self.ym_clock_pos, self.render_audio);
            *self.ym_clock_pos = at;
        }
    }
}

impl Z80Bus for ScotrshtSoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x4000..=0x43FF => self.audio_ram[usize::from(address - 0x4000)],
            0x8000 => {
                *self.sound_latch_pending = false;
                self.sound_latch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0x4000..=0x43FF).contains(&address) {
            self.audio_ram[usize::from(address - 0x4000)] = value;
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        if (port & 0xFE) == 0 {
            self.catch_up_ym(at);
            self.ym.chip.read_port((port & 1) as u8)
        } else {
            0xFF
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if (port & 0xFE) == 0 {
            self.catch_up_ym(at);
            self.ym.chip.write_port((port & 1) as u8, value);
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.sound_latch_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl ScotrshtDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let mut main_rom = load_region_padded(rom_set, "maincpu", 0x10000);
        // Reconstruct MAME ROM_LOAD(0x8000, 0x4000) + ROM_CONTINUE(0x4000, 0x4000).
        swap_halves(&mut main_rom[0x4000..0xC000]);

        let audio_rom = load_region_padded(rom_set, "audiocpu", 0x4000);
        let tiles_rom = load_region_padded(rom_set, "tiles", 0x8000);
        let sprites_rom = load_region_padded(rom_set, "sprites", 0x10000);
        let proms = load_region_padded(rom_set, "proms", 0x500);

        let palette = decode_konami_rgb444_3prom(&proms[0..0x300], 256);
        let mut char_lut = [0u8; 0x100];
        let mut sprite_lut = [0u8; 0x100];
        for i in 0..0x100 {
            char_lut[i] = proms[0x300 + i] & 0x0F;
            sprite_lut[i] = proms[0x400 + i] & 0x0F;
        }

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            tiles_rom,
            sprites_rom,
            palette,
            char_lut,
            sprite_lut,
            main_cpu: Konami1Cpu::new(false, 0x0000),
            audio_cpu: crate::z80::power_on(),
            ym: Ym2203LocalRunner::new((0.40, 0.40)),
            ym_clock_pos: 0,
            colorram: [0; 0x800],
            videoram: [0; 0x800],
            ram: [0; 0x1000],
            scroll: [0; 0x20],
            audio_ram: [0; 0x400],
            irq_enable: false,
            irq_hold: false,
            flipscreen: false,
            charbank: 0,
            palette_bank: 0,
            sound_latch: 0,
            sound_latch_pending: false,
            audio_frac: 0.0,
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn build_dips(&self, input: &FrameInput) -> (u8, u8, u8) {
        let mut dsw1_def = 0xFFu8;
        if self.config.free_play {
            dsw1_def &= 0xF0;
        }
        let dsw1 = dip_override(input.dip_a, self.config.dip_a, dsw1_def);

        let diff = match self.config.difficulty {
            Difficulty::Default | Difficulty::Easiest | Difficulty::Easy => 0x30,
            Difficulty::Normal => 0x20,
            Difficulty::Hard => 0x10,
            Difficulty::Hardest => 0x00,
        };
        // Bit 2 (0x04) must stay 1 (OFF) per scotrsht.cpp notes; demo sounds on (bit 7 = 0).
        let dsw2_def = 0x02 | 0x04 | 0x08 | diff | 0x40;
        let dsw2 = dip_override(input.dip_b, self.config.dip_b, dsw2_def);
        // Bit 1 (0x02) must stay 1 (OFF).
        let dsw3 = 0xFFu8;
        (dsw1, dsw2, dsw3)
    }

    fn render_frame(&mut self) {
        let flip = self.flipscreen;
        let char_bank_pal = 0x80 | (usize::from(self.palette_bank & 7) << 4);
        let spr_bank_pal = usize::from(self.palette_bank & 7) << 4;
        let charbank_shift = usize::from(self.charbank & 1) << 9;

        // 64x32 tilemap with per-column vertical scroll (`scroll[0..32]`).
        for vy in 0..224usize {
            let my = if flip { 255 - (vy + 16) } else { vy + 16 };
            for vx in 0..256usize {
                let mx = if flip { 255 - vx } else { vx };
                let col = (mx >> 3) & 31;
                let tmy = (my + usize::from(self.scroll[col])) & 0xFF;
                let tmx = mx & 0x1FF;
                let tile_idx = ((tmy >> 3) << 6) | (tmx >> 3);
                let attr = self.colorram[tile_idx];
                let code = usize::from(self.videoram[tile_idx])
                    + charbank_shift
                    + (usize::from(attr & 0x40) << 2);
                let color_sub = usize::from(attr & 0x0F);
                let fx = if (attr & 0x10) != 0 { 7 - (tmx & 7) } else { tmx & 7 };
                let fy = if (attr & 0x20) != 0 { 7 - (tmy & 7) } else { tmy & 7 };
                let pen = decode_4bpp_msb_8x8(&self.tiles_rom, code, fx, fy);
                let pal_idx =
                    char_bank_pal | usize::from(self.char_lut[color_sub * 16 + usize::from(pen)]);
                set_fb_pixel(&mut self.fb, vx, vy, self.palette.get(pal_idx));
            }
        }

        // Sprites at $1000..=$10BF (48 sprites, 4 bytes each).
        for offs in (0..0xC0usize).step_by(4) {
            let attr = self.ram[offs + 1];
            let code = usize::from(self.ram[offs]) + (usize::from(attr & 0x40) << 2);
            let color_sub = usize::from(attr & 0x0F);
            let mut flipx = (attr & 0x10) != 0;
            let mut flipy = (attr & 0x20) != 0;
            let mut sx = i32::from(self.ram[offs + 2]) - (i32::from(attr & 0x80) << 1);
            let mut sy = i32::from(self.ram[offs + 3]);
            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                flipy = !flipy;
            }
            for py in 0..16usize {
                let my = sy + py as i32;
                if !(16..240).contains(&my) {
                    continue;
                }
                let src_y = if flipy { 15 - py } else { py };
                for px in 0..16usize {
                    let mx = sx + px as i32;
                    if !(0..256).contains(&mx) {
                        continue;
                    }
                    let src_x = if flipx { 15 - px } else { px };
                    let pen = decode_4bpp_msb_16x16(&self.sprites_rom, code, src_x, src_y);
                    let lut = self.sprite_lut[color_sub * 16 + usize::from(pen)];
                    if lut == 0 {
                        continue;
                    }
                    let pal_idx = spr_bank_pal | usize::from(lut);
                    set_fb_pixel(
                        &mut self.fb,
                        mx as usize,
                        (my - 16) as usize,
                        self.palette.get(pal_idx),
                    );
                }
            }
        }
    }
}

impl ArcadeDriver for ScotrshtDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "MC6809E @ 3.072 MHz, Z80 @ 3.072 MHz, YM2203 @ 3.072 MHz, 256x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (dsw1, dsw2, dsw3) = self.build_dips(input);
        let p1 = pack_konami_player(input, 0, 1);
        let p2 = pack_konami_player(input, 1, 1);
        let system = pack_konami_system(input);

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }
        self.ym.begin_frame();

        // 3.072 MHz / (60 Hz * 264 lines) = ~194 cycles/scanline.
        let main_cycles_per_line = scale_cycles(194, self.config.cpu_speed_percent);
        const SOUND_CYCLES_PER_LINE: u64 = 194;

        for line in 0u16..264 {
            if line == 240 && self.irq_enable {
                self.irq_hold = true;
                self.main_cpu.set_irq(true);
            }

            let mut main_bus = ScotrshtMainBus {
                main_rom: &self.main_rom,
                colorram: &mut self.colorram,
                videoram: &mut self.videoram,
                ram: &mut self.ram,
                scroll: &mut self.scroll,
                irq_enable: &mut self.irq_enable,
                flipscreen: &mut self.flipscreen,
                charbank: &mut self.charbank,
                palette_bank: &mut self.palette_bank,
                sound_latch: &mut self.sound_latch,
                sound_latch_pending: &mut self.sound_latch_pending,
                p1,
                p2,
                system,
                dsw1,
                dsw2,
                dsw3,
            };
            let mut dummy_firq = false;
            run_m6809_hold(
                &mut self.main_cpu,
                &mut main_bus,
                &mut self.irq_hold,
                &mut dummy_firq,
                main_cycles_per_line,
            );

            let snd_target = self.audio_cpu.cycles().saturating_add(SOUND_CYCLES_PER_LINE);
            let mut snd_bus = ScotrshtSoundBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                ym: &mut self.ym,
                ym_clock_pos: &mut self.ym_clock_pos,
                sound_latch: self.sound_latch,
                sound_latch_pending: &mut self.sound_latch_pending,
                render_audio,
            };
            self.audio_cpu.run(&mut snd_bus, snd_target);
            let z80_now = self.audio_cpu.cycles();
            if z80_now > self.ym_clock_pos {
                self.ym.advance_clocks(z80_now - self.ym_clock_pos, render_audio);
                self.ym_clock_pos = z80_now;
            }
        }

        if render_audio {
            self.ym.mix_into(&mut self.mixer, DOUBLE);
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.audio_cpu.reset();
        self.ym.reset();
        self.ym_clock_pos = self.audio_cpu.cycles();
        self.colorram.fill(0);
        self.videoram.fill(0);
        self.ram.fill(0);
        self.scroll.fill(0);
        self.audio_ram.fill(0);
        self.irq_enable = false;
        self.irq_hold = false;
        self.flipscreen = false;
        self.charbank = 0;
        self.palette_bank = 0;
        self.sound_latch = 0;
        self.sound_latch_pending = false;
        self.audio_frac = 0.0;
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();

        let mut bus = ScotrshtMainBus {
            main_rom: &self.main_rom,
            colorram: &mut self.colorram,
            videoram: &mut self.videoram,
            ram: &mut self.ram,
            scroll: &mut self.scroll,
            irq_enable: &mut self.irq_enable,
            flipscreen: &mut self.flipscreen,
            charbank: &mut self.charbank,
            palette_bank: &mut self.palette_bank,
            sound_latch: &mut self.sound_latch,
            sound_latch_pending: &mut self.sound_latch_pending,
            p1: 0xFF,
            p2: 0xFF,
            system: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x7E,
            dsw3: 0xFF,
        };
        self.main_cpu.reset(&mut bus);
        self.main_cpu.set_irq(false);
        self.main_cpu.set_firq(false);
        self.main_cpu.set_nmi(false);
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
        90
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SCTS", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.ym.state(io);
            self.ym_clock_pos.state(io);
            self.colorram.state(io);
            self.videoram.state(io);
            self.ram.state(io);
            self.scroll.state(io);
            self.audio_ram.state(io);
            self.irq_enable.state(io);
            self.irq_hold.state(io);
            self.flipscreen.state(io);
            self.charbank.state(io);
            self.palette_bank.state(io);
            self.sound_latch.state(io);
            self.sound_latch_pending.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

fn create_scotrsht(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(ScotrshtDriver::new(rom_set, config)))
}

// ===========================================================================
// 6. KONAMI TEST BOARD (GX800, `kontest`)
// ===========================================================================

struct KontestDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    palette: Palette,

    z80: Z80Cpu,
    sn_right: Sn76489Stream,
    sn_left: Sn76489Stream,
    ram: [u8; 0x2000],
    control: u8,
    irq_line: bool,

    audio_frac: f64,
    left_mixer: AudioMixer,
    right_mixer: AudioMixer,
    stereo_buf: Vec<i16>,
    fb: Framebuffer,
    mixer: AudioMixer,
}

struct KontestBus<'a> {
    main_rom: &'a [u8],
    ram: &'a mut [u8; 0x2000],
    sn_right: &'a mut Sn76489Stream,
    sn_left: &'a mut Sn76489Stream,
    control: &'a mut u8,
    irq_line: &'a mut bool,
    frame_start_z80: u64,
    frame_cpu_cycles: u64,
    in0: u8,
    in1: u8,
    in2: u8,
    in3: u8,
}

impl KontestBus<'_> {
    #[inline]
    fn sn_offset(&self, at: u64) -> u64 {
        let elapsed = at.saturating_sub(self.frame_start_z80);
        ((elapsed.saturating_mul(25_344)) / self.frame_cpu_cycles.max(1)).min(25_344)
    }
}

impl Z80Bus for KontestBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xE000..=0xFFFF => self.ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xE000..=0xFFFF).contains(&address) {
            self.ram[usize::from(address - 0xE000)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x0C => self.in0,
            0x0D => self.in1,
            0x0E => self.in2,
            0x0F => self.in3,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00 => self.sn_right.write(value, self.sn_offset(at)),
            0x04 => self.sn_left.write(value, self.sn_offset(at)),
            0x08 => {
                if (value & 0x08) == 0 {
                    *self.irq_line = false;
                }
                *self.control = value;
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl KontestDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let main_rom = load_region_padded(rom_set, "maincpu", 0x8000);
        let proms = load_region_padded(rom_set, "proms", 0x20);
        let palette = decode_konami_rgb332_prom(&proms[0..0x20]);

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            main_rom,
            palette,
            z80: crate::z80::power_on(),
            sn_right: Sn76489Stream::new(1_500_000),
            sn_left: Sn76489Stream::new(1_500_000),
            ram: [0; 0x2000],
            control: 0,
            irq_line: false,
            audio_frac: 0.0,
            left_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            right_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            stereo_buf: Vec::with_capacity(2048),
            fb: Framebuffer::new(256, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn render_frame(&mut self) {
        // Visible raster: x = 0..256 (tx = 0..32), y = 16..240 (ty = 2..30).
        for ty in 2..30usize {
            let vy_base = (ty - 2) * 8;
            for tx in 0..32usize {
                let vx_base = tx * 8;
                let tile = usize::from(self.ram[tx | (ty << 6) | 0x820]);
                let attr = usize::from(self.ram[tx | ((ty >> 1) << 6) | 0x20] & 7);
                for yi in 0..8usize {
                    let vy = vy_base + yi;
                    for xi in 0..8usize {
                        let pen = self.ram[(yi << 1) | (xi >> 2) | (tile << 4) | 0x1000];
                        let s = (!xi) & 3;
                        let color = (((pen >> (s | 4)) & 1) << 1) | ((pen >> s) & 1);
                        let pal_idx = usize::from(color) | (attr << 2);
                        set_fb_pixel(&mut self.fb, vx_base + xi, vy, self.palette.get(pal_idx));
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for KontestDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 3.000 MHz, Dual Stereo SN76489A @ 1.500 MHz, 256x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);

        let pack_joy = |p: u16| -> u8 {
            let mut v = 0xFFu8;
            if (p & ArcadePad::UP) != 0 {
                v &= !0x01;
            }
            if (p & ArcadePad::DOWN) != 0 {
                v &= !0x02;
            }
            if (p & ArcadePad::LEFT) != 0 {
                v &= !0x04;
            }
            if (p & ArcadePad::RIGHT) != 0 {
                v &= !0x08;
            }
            v
        };
        let in0 = pack_joy(p1);
        let in1 = pack_joy(p2);

        let mut in2 = 0xFFu8;
        if (p1 & ArcadePad::BTN1) != 0 {
            in2 &= !0x01;
        }
        if (p1 & ArcadePad::BTN2) != 0 {
            in2 &= !0x02;
        }
        if (p1 & ArcadePad::BTN3) != 0 {
            in2 &= !0x04;
        }
        if (p1 & ArcadePad::START) != 0 {
            in2 &= !0x08;
        }
        if (p1 & ArcadePad::COIN) != 0 {
            in2 &= !0x10;
        }
        if input.service_active || (p1 & ArcadePad::TEST) != 0 {
            in2 &= !0x20;
        }
        if (p1 & ArcadePad::SERVICE) != 0 {
            in2 &= !0x40;
        }

        let mut in3 = 0xFFu8;
        if (p2 & ArcadePad::BTN1) != 0 {
            in3 &= !0x01;
        }
        if (p2 & ArcadePad::BTN2) != 0 {
            in3 &= !0x02;
        }
        if (p2 & ArcadePad::BTN3) != 0 {
            in3 &= !0x04;
        }
        if (p2 & ArcadePad::START) != 0 {
            in3 &= !0x08;
        }

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }

        let cycles_per_line = u64::from(scale_cycles(192, self.config.cpu_speed_percent));
        let frame_cpu_cycles = cycles_per_line * 264;
        let frame_start_z80 = self.z80.cycles();

        for line in 0u16..264 {
            if line == 240 && (self.control & 0x08) != 0 {
                self.irq_line = true;
            }
            let target = self.z80.cycles().saturating_add(cycles_per_line);
            let mut bus = KontestBus {
                main_rom: &self.main_rom,
                ram: &mut self.ram,
                sn_right: &mut self.sn_right,
                sn_left: &mut self.sn_left,
                control: &mut self.control,
                irq_line: &mut self.irq_line,
                frame_start_z80,
                frame_cpu_cycles,
                in0,
                in1,
                in2,
                in3,
            };
            self.z80.run(&mut bus, target);
        }

        // Advance both SN76489A chips and pan stereo (sn_left -> L, sn_right -> R).
        if render_audio {
            self.left_mixer.begin_frame(sample_count);
            self.right_mixer.begin_frame(sample_count);
        }
        self.sn_left.finish_frame_exact(
            25_344,
            &mut self.left_mixer,
            route(0.50, SN76489),
            render_audio,
        );
        self.sn_right.finish_frame_exact(
            25_344,
            &mut self.right_mixer,
            route(0.50, SN76489),
            render_audio,
        );
        if render_audio {
            let l_pcm = self.left_mixer.finish_frame(false);
            let r_pcm = self.right_mixer.finish_frame(false);
            self.stereo_buf.clear();
            let frames = sample_count.min(l_pcm.len() / 2).min(r_pcm.len() / 2);
            for i in 0..frames {
                self.stereo_buf.push(l_pcm[i * 2]);
                self.stereo_buf.push(r_pcm[i * 2 + 1]);
            }
            self.mixer.mix_stereo(&self.stereo_buf, 256);
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.z80.reset();
        self.sn_right.reset();
        self.sn_left.reset();
        self.ram.fill(0);
        self.control = 0;
        self.irq_line = false;
        self.audio_frac = 0.0;
        self.left_mixer.reset();
        self.right_mixer.reset();
        self.stereo_buf.clear();
        self.fb.clear([0, 0, 0, 0xFF]);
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
        io.section(*b"KNTS", 1, |io, _| {
            self.z80.state(io);
            self.sn_right.state(io);
            self.sn_left.state(io);
            self.ram.state(io);
            self.control.state(io);
            self.irq_line.state(io);
            self.audio_frac.state(io);
            self.left_mixer.state(io);
            self.right_mixer.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

fn create_kontest(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(KontestDriver::new(rom_set, config)))
}

// ===========================================================================
// 7. MOGURA DESSE (GX141, `mogura`)
// ===========================================================================

struct MoguraDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    main_rom: Vec<u8>,
    palette: Palette,

    z80: Z80Cpu,
    ram: [u8; 0x2000],
    gfxram: [u8; 0x1000],
    tileram: [u8; 0x1000],
    control: u8,
    irq_line: bool,

    ldac: u8,
    rdac: u8,
    dc_l: DcBlocker,
    dc_r: DcBlocker,
    audio_frac: f64,
    dac_events: Vec<(u64, u8, u8)>,
    stereo_buf: Vec<i16>,

    fb: Framebuffer,
    mixer: AudioMixer,
}

struct MoguraBus<'a> {
    main_rom: &'a [u8],
    ram: &'a mut [u8; 0x2000],
    gfxram: &'a mut [u8; 0x1000],
    tileram: &'a mut [u8; 0x1000],
    control: &'a mut u8,
    irq_line: &'a mut bool,
    ldac: &'a mut u8,
    rdac: &'a mut u8,
    dac_events: &'a mut Vec<(u64, u8, u8)>,
    frame_start_z80: u64,
    system: u8,
    players: [u8; 4],
    service: u8,
}

impl Z80Bus for MoguraBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xDFFF => self.ram[usize::from(address - 0xC000)],
            0xE000..=0xEFFF => self.gfxram[usize::from(address - 0xE000)],
            0xF000..=0xFFFF => self.tileram[usize::from(address - 0xF000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xDFFF => self.ram[usize::from(address - 0xC000)] = value,
            0xE000..=0xEFFF => self.gfxram[usize::from(address - 0xE000)] = value,
            0xF000..=0xFFFF => self.tileram[usize::from(address - 0xF000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x08 => self.system,
            0x0C => self.players[0],
            0x0D => self.players[1],
            0x0E => self.players[2],
            0x0F => self.players[3],
            0x10 => self.service,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match port & 0xFF {
            0x00 => {
                if (value & 0x08) == 0 {
                    *self.irq_line = false;
                }
                *self.control = value;
            }
            0x14 => {
                *self.ldac = value >> 4;
                *self.rdac = value & 0x0F;
                self.dac_events.push((
                    at.saturating_sub(self.frame_start_z80),
                    *self.ldac,
                    *self.rdac,
                ));
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_line
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        0xFF
    }
}

impl MoguraDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let main_rom = load_region_padded(rom_set, "maincpu", 0x8000);
        let proms = load_region_padded(rom_set, "proms", 0x20);
        let raw_pal = decode_konami_rgb332_prom(&proms[0..0x20]);

        // mogura.cpp applies bitswap<5>(i, 2, 1, 0, 4, 3) when loading palette entries.
        let mut palette = Palette::new(32);
        for i in 0..32usize {
            let dst = ((i & 0x07) << 2) | ((i >> 3) & 0x03);
            let [r, g, b, _] = raw_pal.get(i);
            palette.set_rgb(dst, r, g, b);
        }

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            main_rom,
            palette,
            z80: crate::z80::power_on(),
            ram: [0; 0x2000],
            gfxram: [0; 0x1000],
            tileram: [0; 0x1000],
            control: 0,
            irq_line: false,
            ldac: 0,
            rdac: 0,
            dc_l: DcBlocker::new(),
            dc_r: DcBlocker::new(),
            audio_frac: 0.0,
            dac_events: Vec::with_capacity(256),
            stereo_buf: Vec::with_capacity(2048),
            fb: Framebuffer::new(320, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        drv
    }

    fn render_frame(&mut self) {
        // Visible raster: x = 0..320 (40 columns), y = 16..240 (rows 2..30).
        for row in 2..30usize {
            let vy_base = (row - 2) * 8;
            for col in 0..40usize {
                let vx_base = col * 8;
                let mapped_col = col ^ ((col >> 1) & 0x10) ^ 0x20;
                let tile_idx = (row << 6) | mapped_col;
                let code = usize::from(self.tileram[tile_idx]);
                let color = usize::from((self.tileram[tile_idx + 0x800] >> 1) & 7);
                let char_base = code * 16;

                for yi in 0..8usize {
                    let vy = vy_base + yi;
                    let b0 = self.gfxram[char_base + yi * 2];
                    let b1 = self.gfxram[char_base + yi * 2 + 1];
                    for xi in 0..8usize {
                        let byte = if xi < 4 { b0 } else { b1 };
                        let shift = 6 - 2 * (xi & 3);
                        let pen = usize::from((byte >> shift) & 3);
                        let pal_idx = color * 4 + pen;
                        set_fb_pixel(&mut self.fb, vx_base + xi, vy, self.palette.get(pal_idx));
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for MoguraDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 3.000 MHz, Dual 4-bit Stereo R2R DAC, 4-Player, 320x224".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let mut system = 0xFFu8;
        for (p, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                system &= !(1 << p);
            }
            if pad.has(ArcadePad::SERVICE) {
                system &= !(1 << (p + 4));
            }
        }
        let mut players = [0xFFu8; 4];
        for (p, slot) in players.iter_mut().enumerate() {
            let mut v = pack_konami_player(input, p, 3);
            if input.pads[p].has(ArcadePad::START) {
                v &= !0x80;
            }
            *slot = v;
        }
        let service =
            if input.service_active || input.pads[0].has(ArcadePad::TEST) { 0xFE } else { 0xFF };

        let sample_count = samples_for_frame(self.rom_set.screen.refresh_hz, &mut self.audio_frac);
        if render_audio {
            self.mixer.begin_frame(sample_count);
        }

        let init_l = self.ldac;
        let init_r = self.rdac;
        self.dac_events.clear();

        let cycles_per_line = u64::from(scale_cycles(192, self.config.cpu_speed_percent));
        let frame_cpu_cycles = cycles_per_line * 264;
        let frame_start_z80 = self.z80.cycles();

        for line in 0u16..264 {
            if line == 240 && (self.control & 0x08) != 0 {
                self.irq_line = true;
            }
            let target = self.z80.cycles().saturating_add(cycles_per_line);
            let mut bus = MoguraBus {
                main_rom: &self.main_rom,
                ram: &mut self.ram,
                gfxram: &mut self.gfxram,
                tileram: &mut self.tileram,
                control: &mut self.control,
                irq_line: &mut self.irq_line,
                ldac: &mut self.ldac,
                rdac: &mut self.rdac,
                dac_events: &mut self.dac_events,
                frame_start_z80,
                system,
                players,
                service,
            };
            self.z80.run(&mut bus, target);
        }

        if render_audio {
            self.stereo_buf.clear();
            let mut cur_l = init_l;
            let mut cur_r = init_r;
            let mut ev_idx = 0usize;
            for i in 0..sample_count {
                let cyc = ((i as u64) * frame_cpu_cycles) / (sample_count as u64);
                while ev_idx < self.dac_events.len() && self.dac_events[ev_idx].0 <= cyc {
                    cur_l = self.dac_events[ev_idx].1;
                    cur_r = self.dac_events[ev_idx].2;
                    ev_idx += 1;
                }
                let raw_l = (f32::from(cur_l) - 7.5) * 1024.0;
                let raw_r = (f32::from(cur_r) - 7.5) * 1024.0;
                let sl = self.dc_l.step(raw_l).clamp(-32767.0, 32767.0) as i16;
                let sr = self.dc_r.step(raw_r).clamp(-32767.0, 32767.0) as i16;
                self.stereo_buf.push(sl);
                self.stereo_buf.push(sr);
            }
            self.mixer.mix_stereo(&self.stereo_buf, 256);
            self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.z80.reset();
        self.ram.fill(0);
        self.gfxram.fill(0);
        self.tileram.fill(0);
        self.control = 0;
        self.irq_line = false;
        self.ldac = 0;
        self.rdac = 0;
        self.dc_l.reset();
        self.dc_r.reset();
        self.audio_frac = 0.0;
        self.dac_events.clear();
        self.stereo_buf.clear();
        self.fb.clear([0, 0, 0, 0xFF]);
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
        io.section(*b"MGRA", 1, |io, _| {
            self.z80.state(io);
            self.ram.state(io);
            self.gfxram.state(io);
            self.tileram.state(io);
            self.control.state(io);
            self.irq_line.state(io);
            self.ldac.state(io);
            self.rdac.state(io);
            self.dc_l.state(io);
            self.dc_r.state(io);
            self.audio_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.ram)
    }
}

fn create_mogura(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(MoguraDriver::new(rom_set, config)))
}
