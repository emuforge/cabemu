//! SNK 68000 (`snk68`, 1988-1989) arcade board driver.
//!
//! Covers all 17 parent and clone sets across two SNK 68000 board revisions:
//! - A7008 (`pow`, `powa`, `powj`, `powbl`, `streetsm`):
//!   MC68000 @ 9 MHz (`18 MHz / 2`), Z80 @ 4 MHz (`8 MHz / 2`), YM3812 @ 4 MHz,
//!   uPD7759 @ 640 kHz (omitted on `powbl`), 8-bit foreground tilemap at
//!   `0x100000`, Alpha68K 96-column sprite system at `0x200000`, 2048-entry
//!   Alpha68K resistor-DAC palette at `0x400000`.
//! - A8007 / A7007 (`streetsm1`, `streetsmw`, `streetsmj`, `streetsmwbl`,
//!   `ikari3`, `ikari3w`, `ikari3u`, `ikari3j`, `ikari3k`, `searchar`,
//!   `searcharu`, `searcharj`):
//!   Adds extra 256 KiB main ROM bank at `0x300000`, swapped sprite/foreground
//!   VRAM mapping (sprites at `0x100000`, 16-bit foreground tilemap with
//!   `TILE_FORCE_LAYER0` bit 15 at `0x200000`), control-inversion protection
//!   register at `0x080007`, bidirectional sound latch (`soundlatch2` at
//!   `0x0F8000`), and 12-way optical rotary joysticks (`ikari3*`, `searchar*`).
//!
//! Modern gamepad rotary mapping (`ikari3*` and `searchar*`):
//! - Left Stick / D-pad: 8-way movement.
//! - Right Stick (`axes[p][2..4]`, `+X` right, `+Y` up): direct 12-way aim angle.
//! - `L1` / `R1` (`ArcadePad::BTN5` / `BTN6`): step rotate CCW / CW with smooth
//!   hold repeat.
//! - Face buttons: `BTN1` Fire, `BTN2` Grenade / Jump, `BTN3` Kick (where used).
//!
//! Derived from audited MAME `mame0289` (`src/mame/snk/snk68.cpp`,
//! `src/mame/shared/alpha68k_spr.cpp`, `src/mame/shared/alpha68k_spr.h`,
//! `src/mame/shared/alpha68k_palette.cpp`, `src/mame/shared/alpha68k_palette.h`,
//! BSD-3-Clause, Bryan McPhail, Acho A. Tang, Nicola Salmoria, Angelo Salese).

use std::f64::consts::TAU;

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, UPD7759, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for SNK 68000 hardware.
pub const DRIVER_ID: &str = "snk68";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 224;
const VIS_Y0: usize = 16;
const VIS_Y1: usize = VIS_Y0 + SCREEN_H;
const TOTAL_LINES: usize = 264;
const PIXELS_PER_LINE: u64 = 384;
const PIXEL_CLOCK_HZ: u64 = 6_000_000;
const FRAME_PIXELS: u64 = PIXELS_PER_LINE * (TOTAL_LINES as u64);

const M68K_CYCLES_PER_LINE: u64 = 576; // 9 MHz * 384 / 6 MHz
const Z80_CYCLES_PER_LINE: u64 = 256; // 4 MHz * 384 / 6 MHz
const YM_CLOCKS_PER_SAMPLE: u64 = 72; // YM3812 @ 4 MHz -> 55,555.56 Hz
const UPD_STEP_CLOCKS: u32 = 16; // 640 kHz / 16 = 40,000 Hz exact sample rate
const UPD_LINE_NUM: u32 = 1024; // 640 kHz * 384 / 6 MHz = 40.96 = 1024 / 25
const UPD_LINE_DEN: u32 = 25;

const PALETTE_ENTRIES: usize = 2048;
const BACKDROP_PEN: usize = PALETTE_ENTRIES - 1;
const ROTARY_REPEAT_FRAMES: u8 = 6;
const RIGHT_STICK_DEADZONE_SQ: i64 = 8_192 * 8_192;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BoardType {
    /// A7008 board (`pow`, `powa`, `powj`, `powbl`, `streetsm`).
    Snk68,
    /// A8007 / A7007 board (`streetsm1`, `streetsmw`, `streetsmj`, `streetsmwbl`,
    /// `ikari3*`, `searchar*`).
    Searchar,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum InputProfile {
    Pow,
    PowJ,
    Streetsm,
    StreetsJ,
    Ikari3,
    Searchar,
}

#[derive(Clone, Copy, Debug)]
struct GameProfile {
    board: BoardType,
    input: InputProfile,
    pow_sprite_tiles: bool,
    has_upd: bool,
    has_rotary: bool,
    bitswap_sprites: bool,
}

impl GameProfile {
    fn from_shortname(name: &str) -> Self {
        match name {
            "pow" | "powa" => Self {
                board: BoardType::Snk68,
                input: InputProfile::Pow,
                pow_sprite_tiles: true,
                has_upd: true,
                has_rotary: false,
                bitswap_sprites: false,
            },
            "powj" => Self {
                board: BoardType::Snk68,
                input: InputProfile::PowJ,
                pow_sprite_tiles: true,
                has_upd: true,
                has_rotary: false,
                bitswap_sprites: false,
            },
            "powbl" => Self {
                board: BoardType::Snk68,
                input: InputProfile::Pow,
                pow_sprite_tiles: true,
                has_upd: false,
                has_rotary: false,
                bitswap_sprites: true,
            },
            "streetsm" => Self {
                board: BoardType::Snk68,
                input: InputProfile::Streetsm,
                pow_sprite_tiles: false,
                has_upd: true,
                has_rotary: false,
                bitswap_sprites: false,
            },
            "streetsm1" => Self {
                board: BoardType::Searchar,
                input: InputProfile::Streetsm,
                pow_sprite_tiles: false,
                has_upd: true,
                has_rotary: false,
                bitswap_sprites: false,
            },
            "streetsmw" | "streetsmj" | "streetsmwbl" => Self {
                board: BoardType::Searchar,
                input: InputProfile::StreetsJ,
                pow_sprite_tiles: false,
                has_upd: true,
                has_rotary: false,
                bitswap_sprites: false,
            },
            "ikari3" | "ikari3w" | "ikari3u" | "ikari3j" | "ikari3k" => Self {
                board: BoardType::Searchar,
                input: InputProfile::Ikari3,
                pow_sprite_tiles: false,
                has_upd: true,
                has_rotary: true,
                bitswap_sprites: false,
            },
            _ => Self {
                board: BoardType::Searchar,
                input: InputProfile::Searchar,
                pow_sprite_tiles: false,
                has_upd: true,
                has_rotary: true,
                bitswap_sprites: false,
            },
        }
    }
}

/// Constructs an SNK 68000 board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Snk68Board::new(rom_set, config)?))
}

/// Alpha68K / Neo Geo resistor-network DAC lookup tables (`[3900, 2200, 1000, 470, 220]` ohms,
/// optional `8200` ohm pulldown for the dark bit). Matches MAME `alpha68k_palette.cpp`.
struct AlphaPaletteLut {
    normal: [u8; 32],
    dark: [u8; 32],
}

impl AlphaPaletteLut {
    fn build() -> Self {
        const RESISTANCES: [f64; 5] = [3900.0, 2200.0, 1000.0, 470.0, 220.0];
        let mut g = [0.0f64; 5];
        let mut sum_g = 0.0f64;
        for i in 0..5 {
            g[i] = 1.0 / RESISTANCES[i];
            sum_g += g[i];
        }
        let sum_g_dark = sum_g + (1.0 / 8200.0);
        let mut w_norm = [0.0f64; 5];
        let mut w_dark = [0.0f64; 5];
        for i in 0..5 {
            w_norm[i] = 255.0 * (g[i] / sum_g);
            w_dark[i] = 255.0 * (g[i] / sum_g_dark);
        }

        let mut normal = [0u8; 32];
        let mut dark = [0u8; 32];
        for i in 0..32usize {
            let mut acc_n = 0.0f64;
            let mut acc_d = 0.0f64;
            for bit in 0..5 {
                if (i & (1 << bit)) != 0 {
                    acc_n += w_norm[bit];
                    acc_d += w_dark[bit];
                }
            }
            normal[i] = (acc_n + 0.5).clamp(0.0, 255.0) as u8;
            dark[i] = (acc_d + 0.5).clamp(0.0, 255.0) as u8;
        }
        Self { normal, dark }
    }

    #[inline]
    fn decode(&self, pal_data: u16, shift: u32) -> [u8; 4] {
        let is_dark = (pal_data & 0x8000) != 0;
        let r = ((((pal_data >> 14) & 0x01) | ((pal_data >> 7) & 0x1E)) >> shift) as usize;
        let g = ((((pal_data >> 13) & 0x01) | ((pal_data >> 3) & 0x1E)) >> shift) as usize;
        let b = ((((pal_data >> 12) & 0x01) | ((pal_data << 1) & 0x1E)) >> shift) as usize;
        let tbl = if is_dark { &self.dark } else { &self.normal };
        [tbl[r & 31], tbl[g & 31], tbl[b & 31], 0xFF]
    }
}

#[inline]
fn read_bit_msb(data: &[u8], bit_off: usize) -> u8 {
    let byte = data.get(bit_off >> 3).copied().unwrap_or(0);
    (byte >> (7 - (bit_off & 7))) & 1
}

/// Decodes MAME `snk68` `charlayout` (8x8x4, 16 bytes/tile per half).
fn decode_snk68_chars(rom: &[u8]) -> (Vec<u8>, usize) {
    let half_bytes = rom.len() / 2;
    let half_bits = half_bytes * 8;
    let count = half_bytes / 16;
    let mut out = vec![0u8; count * 64];
    const XOFF: [usize; 8] = [67, 66, 65, 64, 3, 2, 1, 0];
    let planes = [0, 4, half_bits, half_bits + 4];

    for t in 0..count {
        let base_bit = t * 128;
        let dst = &mut out[t * 64..(t + 1) * 64];
        for y in 0..8 {
            let y_bit = base_bit + y * 8;
            for x in 0..8 {
                let bit_pos = y_bit + XOFF[x];
                let p0 = read_bit_msb(rom, bit_pos + planes[0]);
                let p1 = read_bit_msb(rom, bit_pos + planes[1]);
                let p2 = read_bit_msb(rom, bit_pos + planes[2]);
                let p3 = read_bit_msb(rom, bit_pos + planes[3]);
                dst[y * 8 + x] = (p0 << 3) | (p1 << 2) | (p2 << 1) | p3;
            }
        }
    }
    (out, count)
}

#[inline]
fn bitswap_powbl(v: u8) -> u8 {
    // MAME init_powbl: bitswap(v, 7, 3, 6, 2, 5, 1, 4, 0)
    (((v >> 7) & 1) << 7)
        | (((v >> 3) & 1) << 6)
        | (((v >> 6) & 1) << 5)
        | (((v >> 2) & 1) << 4)
        | (((v >> 5) & 1) << 3)
        | (((v >> 1) & 1) << 2)
        | (((v >> 4) & 1) << 1)
        | (v & 1)
}

/// Decodes MAME `snk68` `spritelayout` (16x16x4, 64 bytes/tile per half).
fn decode_snk68_sprites(rom: &[u8], bitswap: bool) -> (Vec<u8>, usize) {
    let half_bytes = rom.len() / 2;
    let count = half_bytes / 64;
    let mut out = vec![0u8; count * 256];

    for t in 0..count {
        let tile_off = t * 64;
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            let row_dst = &mut dst[y * 16..(y + 1) * 16];
            for half_x in 0..2 {
                let off = tile_off + if half_x == 0 { 32 } else { 0 } + y * 2;
                let mut p0 = rom[off];
                let mut p1 = rom[off + 1];
                let mut p2 = rom[half_bytes + off];
                let mut p3 = rom[half_bytes + off + 1];
                if bitswap {
                    p0 = bitswap_powbl(p0);
                    p1 = bitswap_powbl(p1);
                    p2 = bitswap_powbl(p2);
                    p3 = bitswap_powbl(p3);
                }
                let x_base = half_x * 8;
                for bx in 0..8 {
                    row_dst[x_base + bx] = (((p0 >> bx) & 1) << 3)
                        | (((p1 >> bx) & 1) << 2)
                        | (((p2 >> bx) & 1) << 1)
                        | ((p3 >> bx) & 1);
                }
            }
        }
    }
    (out, count)
}

#[inline]
fn read_be_u16(buf: &[u8], off: usize) -> u16 {
    if off + 1 < buf.len() {
        u16::from_be_bytes([buf[off], buf[off + 1]])
    } else if off < buf.len() {
        u16::from(buf[off]) << 8
    } else {
        0xFFFF
    }
}

#[inline]
fn write_u16_hi(slot: &mut u16, val: u8) {
    *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
}

#[inline]
fn write_u16_lo(slot: &mut u16, val: u8) {
    *slot = (*slot & 0xFF00) | u16::from(val);
}

/// Computes the 12-way SNK LS-30 rotary sector (`0..=11`) from right-stick axes
/// (`+X` right, `+Y` up): `0` = Up, `3` = Left, `6` = Down, `9` = Right (CCW).
fn right_stick_to_rotary12(rx: i16, ry: i16) -> Option<u8> {
    let fx = i64::from(rx);
    let fy = i64::from(ry);
    if fx * fx + fy * fy < RIGHT_STICK_DEADZONE_SQ {
        return None;
    }
    let mut angle = (-f64::from(rx)).atan2(f64::from(ry));
    if angle < 0.0 {
        angle += TAU;
    }
    let sector = ((angle * 12.0 / TAU) + 0.5).floor() as u8 % 12;
    Some(sector)
}

struct Snk68Audio {
    rom: Vec<u8>,
    upd_rom: Vec<u8>,
    has_upd: bool,
    ram: Vec<u8>,
    soundlatch: u8,
    soundlatch2: u8,
    nmi_pending: bool,
    ym: Opl,
    ym_last_cycle: u64,
    ym_clock_rem: u64,
    ym_buf: Vec<i16>,
    upd: Upd7759,
    upd_frac: u32,
    upd_clock_accum: u32,
    upd_hpf_x: f64,
    upd_hpf_y: f64,
    upd_buf: Vec<i16>,
    render_audio: bool,
}

impl Snk68Audio {
    fn new(rom: Vec<u8>, upd_rom: Vec<u8>, has_upd: bool) -> Self {
        Self {
            rom,
            upd_rom,
            has_upd,
            ram: vec![0u8; 0x800],
            soundlatch: 0,
            soundlatch2: 0,
            nmi_pending: false,
            ym: Opl::ym3812(),
            ym_last_cycle: 0,
            ym_clock_rem: 0,
            ym_buf: Vec::with_capacity(1024),
            upd: Upd7759::new(UpdMode::Standalone),
            upd_frac: 0,
            upd_clock_accum: 0,
            upd_hpf_x: 0.0,
            upd_hpf_y: 0.0,
            upd_buf: Vec::with_capacity(1024),
            render_audio: false,
        }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.soundlatch = 0;
        self.soundlatch2 = 0;
        self.nmi_pending = false;
        self.ym.reset();
        self.ym_last_cycle = 0;
        self.ym_clock_rem = 0;
        self.ym_buf.clear();
        self.upd = Upd7759::new(UpdMode::Standalone);
        self.upd_frac = 0;
        self.upd_clock_accum = 0;
        self.upd_hpf_x = 0.0;
        self.upd_hpf_y = 0.0;
        self.upd_buf.clear();
    }

    fn sync_ym_to(&mut self, z80_cycle: u64) {
        if z80_cycle <= self.ym_last_cycle {
            return;
        }
        let delta = z80_cycle - self.ym_last_cycle;
        self.ym_last_cycle = z80_cycle;
        let total = self.ym_clock_rem + delta;
        let samples = total / YM_CLOCKS_PER_SAMPLE;
        self.ym_clock_rem = total % YM_CLOCKS_PER_SAMPLE;
        if samples == 0 {
            return;
        }
        if self.render_audio {
            for _ in 0..samples {
                self.ym_buf.push(self.ym.step_sample());
            }
        } else {
            self.ym.step_timers_only(samples as u32);
        }
    }

    fn step_upd_line(&mut self) {
        if !self.has_upd {
            return;
        }
        self.upd_frac += UPD_LINE_NUM;
        let clocks = self.upd_frac / UPD_LINE_DEN;
        self.upd_frac %= UPD_LINE_DEN;
        self.upd_clock_accum += clocks;
        while self.upd_clock_accum >= UPD_STEP_CLOCKS {
            self.upd_clock_accum -= UPD_STEP_CLOCKS;
            let raw = self.upd.step_clocks(UPD_STEP_CLOCKS, &self.upd_rom);
            // Single-pole AC-coupling DC blocker (~25 Hz cutoff at 40 kHz) matching the board
            // output capacitor and removing slow ADPCM DC drift / end-of-phrase pops.
            let x = f64::from(raw);
            let mut y = x - self.upd_hpf_x + 0.996 * self.upd_hpf_y;
            if y.abs() < 1e-6 {
                y = 0.0;
            }
            self.upd_hpf_x = x;
            self.upd_hpf_y = y;
            if self.render_audio {
                self.upd_buf.push(y.round().clamp(-32768.0, 32767.0) as i16);
            }
        }
    }
}

impl Stateful for Snk68Audio {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"S68A", 2, |io, v| {
            self.ram.state(io);
            self.soundlatch.state(io);
            self.soundlatch2.state(io);
            self.nmi_pending.state(io);
            self.ym.state(io);
            self.ym_last_cycle.state(io);
            self.ym_clock_rem.state(io);
            self.upd.state(io);
            self.upd_frac.state(io);
            self.upd_clock_accum.state(io);
            if v >= 2 {
                self.upd_hpf_x.state(io);
                self.upd_hpf_y.state(io);
            } else if io.loading() {
                self.upd_hpf_x = 0.0;
                self.upd_hpf_y = 0.0;
            }
        });
    }
}

impl Z80Bus for Snk68Audio {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.ram[usize::from(address - 0xF000)],
            0xF800 => self.soundlatch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xF000..=0xF7FF => self.ram[usize::from(address - 0xF000)] = value,
            0xF800 => self.soundlatch2 = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.sync_ym_to(at);
        match port & 0xFF {
            0x00 => self.ym.read_status(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.sync_ym_to(at);
        match port & 0xFF {
            0x00 => self.ym.write_port(0, value),
            0x20 => self.ym.write_port(1, value),
            0x40 if self.has_upd => {
                // MAME d7759_write_port_0_w: port_w(data); start_w(0); start_w(1).
                self.upd.write_port(value);
                if !self.upd.is_reset() && !self.upd.busy() {
                    let _ = self.upd.start_phrase(value, &self.upd_rom);
                }
            }
            0x80 if self.has_upd => {
                // MAME reset_w(BIT(data, 7)): active-low /RESET pin.
                self.upd.set_reset((value & 0x80) == 0);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.sync_ym_to(at);
        self.ym.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.sync_ym_to(at);
        if self.ym.irq() {
            at
        } else {
            at.saturating_add(YM_CLOCKS_PER_SAMPLE.saturating_sub(self.ym_clock_rem).max(1))
        }
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let pending = self.nmi_pending;
        self.nmi_pending = false;
        pending
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.nmi_pending { at } else { u64::MAX }
    }
}

struct Snk68State {
    profile: GameProfile,
    main_rom: Vec<u8>,
    chars: Vec<u8>,
    chars_count: usize,
    sprites: Vec<u8>,
    sprites_count: usize,
    pal_lut: AlphaPaletteLut,

    wram: Vec<u8>,
    fg_videoram: Vec<u16>,
    spriteram: Vec<u16>,
    pal_raw: Vec<u16>,
    palette: Vec<[u8; 4]>,

    flip_screen: bool,
    sprite_flip_axis: bool,
    fg_tile_offset: u32,
    invert_controls: u8,
    irq1_pending: bool,

    // 12-way rotary joystick state for P1 and P2.
    rotary_pos: [u8; 2],
    rotary_ccw_hold: [u8; 2],
    rotary_cw_hold: [u8; 2],

    audio_cpu: Z80Cpu,
    audio: Snk68Audio,
    line_m68k_start: u64,
    line_z80_start: u64,

    input: FrameInput,
    cfg: DriverConfig,
}

impl Snk68State {
    fn reset(&mut self) {
        self.wram.fill(0);
        if self.profile.board == BoardType::Snk68 {
            self.fg_videoram.fill(0xFF00);
        } else {
            self.fg_videoram.fill(0);
        }
        for (i, slot) in self.spriteram.iter_mut().enumerate() {
            *slot = if (i & 1) == 0 { 0xFF00 } else { 0 };
        }
        self.pal_raw.fill(0);
        self.recompute_all_palette();
        self.flip_screen = false;
        self.sprite_flip_axis = false;
        self.fg_tile_offset = 0;
        self.invert_controls = 0;
        self.irq1_pending = false;
        self.rotary_pos = [0; 2];
        self.rotary_ccw_hold = [0; 2];
        self.rotary_cw_hold = [0; 2];
        self.audio_cpu = crate::z80::power_on();
        self.audio.reset();
        self.line_m68k_start = 0;
        self.line_z80_start = 0;
    }

    fn recompute_all_palette(&mut self) {
        let shift = if (self.pal_raw[0] & 0x7FFF) == 0 { 0 } else { 2 };
        for (i, &raw) in self.pal_raw.iter().enumerate() {
            self.palette[i] = self.pal_lut.decode(raw, shift);
        }
    }

    fn write_pal_word(&mut self, idx: usize, val: u16) {
        if idx >= PALETTE_ENTRIES {
            return;
        }
        self.pal_raw[idx] = val;
        if idx == 0 {
            self.recompute_all_palette();
        } else {
            self.palette[idx] = self.pal_lut.decode(val, 0);
        }
    }

    fn update_rotary(&mut self) {
        if !self.profile.has_rotary {
            return;
        }
        for p in 0..2 {
            let ax = self.input.axes[p];
            if let Some(sector) = right_stick_to_rotary12(ax[2], ax[3]) {
                self.rotary_pos[p] = sector;
                self.rotary_ccw_hold[p] = 0;
                self.rotary_cw_hold[p] = 0;
                continue;
            }
            let pad = self.input.pads[p];
            let ccw = pad.has(ArcadePad::BTN5);
            let cw = pad.has(ArcadePad::BTN6);

            if ccw && !cw {
                if self.rotary_ccw_hold[p] == 0 {
                    self.rotary_pos[p] = (self.rotary_pos[p] + 1) % 12;
                    self.rotary_ccw_hold[p] = ROTARY_REPEAT_FRAMES;
                } else {
                    self.rotary_ccw_hold[p] -= 1;
                }
                self.rotary_cw_hold[p] = 0;
            } else if cw && !ccw {
                if self.rotary_cw_hold[p] == 0 {
                    self.rotary_pos[p] = (self.rotary_pos[p] + 11) % 12;
                    self.rotary_cw_hold[p] = ROTARY_REPEAT_FRAMES;
                } else {
                    self.rotary_cw_hold[p] -= 1;
                }
                self.rotary_ccw_hold[p] = 0;
            } else {
                self.rotary_ccw_hold[p] = 0;
                self.rotary_cw_hold[p] = 0;
            }
        }
    }

    fn sync_audio_to_m68k(&mut self, m68k_at: u64) {
        let elapsed_m68k = m68k_at.saturating_sub(self.line_m68k_start);
        let z80_offset = (elapsed_m68k.saturating_mul(Z80_CYCLES_PER_LINE) / M68K_CYCLES_PER_LINE)
            .min(Z80_CYCLES_PER_LINE);
        let target_z80 = self.line_z80_start.saturating_add(z80_offset);
        if target_z80 > self.audio_cpu.cycles() {
            self.audio_cpu.run(&mut self.audio, target_z80);
            self.audio.sync_ym_to(self.audio_cpu.cycles());
        }
    }

    fn encode_player(&self, player: usize) -> u8 {
        let pad = self.input.pads[player];
        let ax = self.input.axes[player];
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::UP) || ax[1] > 12_000 {
            v &= !0x01;
        }
        if pad.has(ArcadePad::DOWN) || ax[1] < -12_000 {
            v &= !0x02;
        }
        if pad.has(ArcadePad::LEFT) || ax[0] < -12_000 {
            v &= !0x04;
        }
        if pad.has(ArcadePad::RIGHT) || ax[0] > 12_000 {
            v &= !0x08;
        }
        match self.profile.input {
            InputProfile::Pow | InputProfile::PowJ => {
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x40;
                }
            }
            InputProfile::Streetsm | InputProfile::StreetsJ | InputProfile::Ikari3 => {
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN3) {
                    v &= !0x20;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x40;
                }
            }
            InputProfile::Searchar => {
                if pad.has(ArcadePad::BTN1) {
                    v &= !0x10;
                }
                if pad.has(ArcadePad::BTN2) {
                    v &= !0x20;
                }
            }
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_system(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x01;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x02;
        }
        if p1.has(ArcadePad::COIN) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x20;
        }
        v
    }

    fn read_dsw1(&self) -> u16 {
        let mut hi: u8 = match self.profile.input {
            InputProfile::Pow | InputProfile::PowJ => 0x10, // Lives = 3
            InputProfile::Streetsm
            | InputProfile::StreetsJ
            | InputProfile::Ikari3
            | InputProfile::Searchar => 0x00,
        };
        if self.cfg.free_play {
            match self.profile.input {
                InputProfile::Streetsm | InputProfile::Ikari3 => hi |= 0x0C,
                InputProfile::Searchar => hi |= 0x30,
                InputProfile::Pow | InputProfile::PowJ | InputProfile::StreetsJ => {}
            }
        }
        if self.cfg.dip_a != 0 {
            hi ^= self.cfg.dip_a;
        } else if self.input.dip_a != 0 {
            hi ^= self.input.dip_a;
        }
        (u16::from(hi) << 8) | 0x00FF
    }

    fn read_dsw2(&self) -> u16 {
        let mut hi: u8 = match self.profile.input {
            InputProfile::Ikari3 => 0x80, // Difficulty = Normal
            _ => 0x00,                    // Difficulty = Normal, Demo Sounds On
        };
        match self.profile.input {
            InputProfile::Ikari3 => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => hi &= !0xC0,
                Difficulty::Normal => hi = (hi & !0xC0) | 0x80,
                Difficulty::Hard => hi = (hi & !0xC0) | 0x40,
                Difficulty::Hardest => hi |= 0xC0,
            },
            _ => match self.cfg.difficulty {
                Difficulty::Default => {}
                Difficulty::Easiest | Difficulty::Easy => hi = (hi & !0xC0) | 0x80,
                Difficulty::Normal => hi &= !0xC0,
                Difficulty::Hard => hi = (hi & !0xC0) | 0x40,
                Difficulty::Hardest => hi |= 0xC0,
            },
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            hi |= 0x01;
        }
        if self.cfg.dip_b != 0 {
            hi ^= self.cfg.dip_b;
        } else if self.input.dip_b != 0 {
            hi ^= self.input.dip_b;
        }
        (u16::from(hi) << 8) | 0x00FF
    }

    fn rotary_1_r(&self) -> u16 {
        if !self.profile.has_rotary {
            return 0xFF00;
        }
        let bit = 1u16 << (self.rotary_pos[0] % 12);
        ((!bit) << 8) & 0xFF00
    }

    fn rotary_2_r(&self) -> u16 {
        if !self.profile.has_rotary {
            return 0xFF00;
        }
        let bit = 1u16 << (self.rotary_pos[1] % 12);
        ((!bit) << 8) & 0xFF00
    }

    fn rotary_lsb_r(&self) -> u16 {
        if !self.profile.has_rotary {
            return 0xFF00;
        }
        let b0 = !(1u16 << (self.rotary_pos[0] % 12));
        let b1 = !(1u16 << (self.rotary_pos[1] % 12));
        ((b1 << 4) & 0xF000) | (b0 & 0x0F00)
    }

    fn read_spriteram_word(&self, offset: usize) -> u16 {
        let w = self.spriteram[offset];
        if (offset & 1) == 0 { w | 0xFF00 } else { w }
    }

    fn write_spriteram_word(&mut self, offset: usize, mut val: u16) {
        if (offset & 1) == 0 {
            val |= 0xFF00;
        }
        self.spriteram[offset] = val;
    }

    fn write_spriteram_byte(&mut self, byte_off: usize, val: u8) {
        let offset = byte_off >> 1;
        if (byte_off & 1) == 0 {
            if (offset & 1) == 0 {
                self.spriteram[offset] |= 0xFF00;
            } else {
                write_u16_hi(&mut self.spriteram[offset], val);
            }
        } else {
            write_u16_lo(&mut self.spriteram[offset], val);
            if (offset & 1) == 0 {
                self.spriteram[offset] |= 0xFF00;
            }
        }
    }

    fn read_fg_word(&self, offset: usize) -> u16 {
        let idx = offset & 0x07FF;
        if self.profile.board == BoardType::Snk68 {
            self.fg_videoram[idx] | 0xFF00
        } else {
            self.fg_videoram[idx]
        }
    }

    fn write_fg_word(&mut self, offset: usize, val: u16) {
        let idx = offset & 0x07FF;
        if self.profile.board == BoardType::Snk68 {
            self.fg_videoram[idx] = val | 0xFF00;
        } else {
            self.fg_videoram[idx] = val;
        }
    }

    fn write_fg_byte(&mut self, byte_off: usize, val: u8) {
        let idx = (byte_off & 0x0FFF) >> 1;
        if self.profile.board == BoardType::Snk68 {
            if (byte_off & 1) != 0 {
                self.fg_videoram[idx] = 0xFF00 | u16::from(val);
            }
        } else if (byte_off & 1) == 0 {
            write_u16_hi(&mut self.fg_videoram[idx], val);
        } else {
            write_u16_lo(&mut self.fg_videoram[idx], val);
        }
    }

    fn write_flipscreen(&mut self, data: u8) {
        self.flip_screen = (data & 0x08) != 0;
        self.sprite_flip_axis = (data & 0x04) != 0;
        if self.profile.board == BoardType::Snk68 {
            self.fg_tile_offset = u32::from(data & 0x70) << 4;
        }
    }

    fn write_sound_cmd(&mut self, data: u8, at: u64) {
        self.sync_audio_to_m68k(at);
        self.audio.soundlatch = data;
        self.audio.nmi_pending = true;
    }

    fn read_word_internal(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.profile.board {
            BoardType::Snk68 => match a {
                0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom, a as usize),
                0x04_0000..=0x04_3FFF => read_be_u16(&self.wram, (a - 0x04_0000) as usize),
                0x08_0000 => {
                    (u16::from(self.encode_player(1)) << 8) | u16::from(self.encode_player(0))
                }
                0x0C_0000 => u16::from(self.read_system()),
                0x0E_0000 | 0x0E_8000 => 0xFFFF,
                0x0F_0000 => self.read_dsw1(),
                0x0F_0008 => self.read_dsw2(),
                0x10_0000..=0x10_1FFF => self.read_fg_word(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_7FFF => self.read_spriteram_word(((a - 0x20_0000) >> 1) as usize),
                0x40_0000..=0x40_0FFF => self.pal_raw[((a - 0x40_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
            BoardType::Searchar => match a {
                0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom, a as usize),
                0x04_0000..=0x04_3FFF => read_be_u16(&self.wram, (a - 0x04_0000) as usize),
                0x08_0000 => u16::from(self.encode_player(0) ^ self.invert_controls),
                0x08_0002 => u16::from(self.encode_player(1) ^ self.invert_controls),
                0x08_0004 => u16::from(self.read_system() ^ self.invert_controls),
                0x0C_0000 => self.rotary_1_r(),
                0x0C_8000 => self.rotary_2_r(),
                0x0D_0000 => self.rotary_lsb_r(),
                0x0E_0000 | 0x0E_8000 => 0xFFFF,
                0x0F_0000 => self.read_dsw1(),
                0x0F_0008 => self.read_dsw2(),
                0x0F_8000 => {
                    self.sync_audio_to_m68k(at);
                    (u16::from(self.audio.soundlatch2) << 8) | 0x00FF
                }
                0x10_0000..=0x10_7FFF => self.read_spriteram_word(((a - 0x10_0000) >> 1) as usize),
                0x20_0000..=0x20_1FFF => self.read_fg_word(((a - 0x20_0000) >> 1) as usize),
                0x30_0000..=0x33_FFFF => {
                    read_be_u16(&self.main_rom, 0x40000 + (a - 0x30_0000) as usize)
                }
                0x40_0000..=0x40_0FFF => self.pal_raw[((a - 0x40_0000) >> 1) as usize],
                _ => 0xFFFF,
            },
        }
    }

    fn write_word_internal(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0xFF_FFFE;
        match self.profile.board {
            BoardType::Snk68 => match a {
                0x04_0000..=0x04_3FFF => {
                    let off = (a - 0x04_0000) as usize;
                    let [hi, lo] = val.to_be_bytes();
                    self.wram[off] = hi;
                    self.wram[off + 1] = lo;
                }
                0x08_0000 => self.write_sound_cmd((val >> 8) as u8, at),
                0x0C_0000 => self.write_flipscreen((val & 0xFF) as u8),
                0x10_0000..=0x10_1FFF => self.write_fg_word(((a - 0x10_0000) >> 1) as usize, val),
                0x20_0000..=0x20_7FFF => {
                    self.write_spriteram_word(((a - 0x20_0000) >> 1) as usize, val);
                }
                0x40_0000..=0x40_0FFF => {
                    self.write_pal_word(((a - 0x40_0000) >> 1) as usize, val);
                }
                _ => {}
            },
            BoardType::Searchar => match a {
                0x04_0000..=0x04_3FFF => {
                    let off = (a - 0x04_0000) as usize;
                    let [hi, lo] = val.to_be_bytes();
                    self.wram[off] = hi;
                    self.wram[off + 1] = lo;
                }
                0x08_0000 => self.write_sound_cmd((val >> 8) as u8, at),
                0x08_0006 => {
                    self.invert_controls = if (val & 0xFF) == 0x07 { 0xFF } else { 0x00 };
                }
                0x0C_0000 => self.write_flipscreen((val & 0xFF) as u8),
                0x10_0000..=0x10_7FFF => {
                    self.write_spriteram_word(((a - 0x10_0000) >> 1) as usize, val);
                }
                0x20_0000..=0x20_1FFF => self.write_fg_word(((a - 0x20_0000) >> 1) as usize, val),
                0x40_0000..=0x40_0FFF => {
                    self.write_pal_word(((a - 0x40_0000) >> 1) as usize, val);
                }
                _ => {}
            },
        }
    }

    fn write_byte_internal(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0xFF_FFFF;
        let even = (a & 1) == 0;
        match self.profile.board {
            BoardType::Snk68 => match a {
                0x04_0000..=0x04_3FFF => self.wram[(a - 0x04_0000) as usize] = val,
                0x08_0000 => self.write_sound_cmd(val, at),
                0x0C_0001 => self.write_flipscreen(val),
                0x10_0000..=0x10_1FFF => self.write_fg_byte((a - 0x10_0000) as usize, val),
                0x20_0000..=0x20_7FFF => self.write_spriteram_byte((a - 0x20_0000) as usize, val),
                0x40_0000..=0x40_0FFF => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    let mut w = self.pal_raw[idx];
                    if even {
                        write_u16_hi(&mut w, val);
                    } else {
                        write_u16_lo(&mut w, val);
                    }
                    self.write_pal_word(idx, w);
                }
                _ => {}
            },
            BoardType::Searchar => match a {
                0x04_0000..=0x04_3FFF => self.wram[(a - 0x04_0000) as usize] = val,
                0x08_0000 => self.write_sound_cmd(val, at),
                0x08_0007 => self.invert_controls = if val == 0x07 { 0xFF } else { 0x00 },
                0x0C_0001 => self.write_flipscreen(val),
                0x10_0000..=0x10_7FFF => self.write_spriteram_byte((a - 0x10_0000) as usize, val),
                0x20_0000..=0x20_1FFF => self.write_fg_byte((a - 0x20_0000) as usize, val),
                0x40_0000..=0x40_0FFF => {
                    let idx = ((a - 0x40_0000) >> 1) as usize;
                    let mut w = self.pal_raw[idx];
                    if even {
                        write_u16_hi(&mut w, val);
                    } else {
                        write_u16_lo(&mut w, val);
                    }
                    self.write_pal_word(idx, w);
                }
                _ => {}
            },
        }
    }

    /// Renders one visible scanline `sy` (`16..240`) directly into `fb` at row `sy - 16`.
    ///
    /// Rendering per scanline matches MAME's `alpha68k_spr` partial scanline updates
    /// (required for mid-frame sprite RAM writes such as the stage 1 pillar in `pow`).
    fn render_scanline(&self, sy: usize, fb: &mut Framebuffer) {
        let fb_y = sy - VIS_Y0;
        let rgba = fb.rgba_mut();
        let row_base = fb_y * SCREEN_W * 4;
        let row = &mut rgba[row_base..row_base + SCREEN_W * 4];

        // 1. Fill backdrop pen (2047).
        let bg_color = self.palette[BACKDROP_PEN];
        for px in row.as_chunks_mut::<4>().0 {
            *px = bg_color;
        }

        let flip = self.flip_screen;

        // 2. Alpha68K 96-column sprite system in priority order: group 2, group 3, group 1.
        if self.sprites_count > 0 {
            for &group in &[2usize, 3, 1] {
                let mut offs = 0usize;
                while offs < 0x800 {
                    let raw_mx = i32::from(self.spriteram[offs + 2 * group] & 0xFF);
                    let raw_my = i32::from(self.spriteram[offs + 2 * group + 1]);
                    let mut mx = (raw_mx << 4) | ((raw_my >> 12) & 0x0F);
                    mx = ((mx + 16) & 0x1FF) - 16;

                    if mx >= SCREEN_W as i32 || mx + 16 <= 0 {
                        // Still apply flip check before skipping.
                        if !flip {
                            offs += 0x40;
                            continue;
                        }
                    }

                    let mut my = -raw_my;
                    if flip {
                        mx = 240 - mx;
                        my = 240 - my;
                    }
                    if mx >= SCREEN_W as i32 || mx + 16 <= 0 {
                        offs += 0x40;
                        continue;
                    }

                    // Each column is 32 tiles (512 px) tiling [0..512) with no overlap.
                    let my_start = my.rem_euclid(512);
                    let d = ((sy as i32) - my_start).rem_euclid(512);
                    let (tile_slot, tile_y_in) = if flip {
                        (((32 - (d >> 4)) & 31) as usize, (d & 15) as usize)
                    } else {
                        ((d >> 4) as usize, (d & 15) as usize)
                    };

                    // Verify MAME's exact clip check: tile_top in [1..=239] so it does not wrap 511->0.
                    let tile_top = if flip {
                        (my_start - (tile_slot as i32) * 16).rem_euclid(512)
                    } else {
                        (my_start + (tile_slot as i32) * 16).rem_euclid(512)
                    };
                    if tile_top <= (sy as i32) && tile_top + 15 >= (sy as i32) {
                        let td_idx = 0x800 * group + offs + tile_slot * 2;
                        let color = usize::from(self.spriteram[td_idx] & 0x7F);
                        let raw_tile = self.spriteram[td_idx + 1];
                        let (tile, mut fx, mut fy) = if self.profile.pow_sprite_tiles {
                            (
                                usize::from(raw_tile & 0x3FFF),
                                (raw_tile & 0x4000) != 0,
                                (raw_tile & 0x8000) != 0,
                            )
                        } else if self.sprite_flip_axis {
                            (usize::from(raw_tile & 0x7FFF), false, (raw_tile & 0x8000) != 0)
                        } else {
                            (usize::from(raw_tile & 0x7FFF), (raw_tile & 0x8000) != 0, false)
                        };
                        if flip {
                            fx = !fx;
                            fy = !fy;
                        }
                        let ty = if fy { 15 - tile_y_in } else { tile_y_in };
                        let sprite_idx = tile % self.sprites_count;
                        let src_row = sprite_idx * 256 + ty * 16;
                        let pal_base = color * 16;

                        for dx in 0..16i32 {
                            let px = mx + dx;
                            if !(0..SCREEN_W as i32).contains(&px) {
                                continue;
                            }
                            let tx = if fx { 15 - dx as usize } else { dx as usize };
                            let pen = self.sprites[src_row + tx];
                            if pen == 0 {
                                continue;
                            }
                            let dst_off = (px as usize) * 4;
                            row[dst_off..dst_off + 4]
                                .copy_from_slice(&self.palette[pal_base + usize::from(pen)]);
                        }
                    }

                    offs += 0x40;
                }
            }
        }

        // 3. Foreground 8x8 tilemap (32x32, TILEMAP_SCAN_COLS, transparent pen 0 unless force_layer0).
        if self.chars_count > 0 {
            let eff_y = if flip { 255 - sy } else { sy };
            let tile_row = eff_y >> 3;
            let fine_y = eff_y & 7;

            for fb_x in 0..SCREEN_W {
                let eff_x = if flip { 255 - fb_x } else { fb_x };
                let tile_col = eff_x >> 3;
                let fine_x = eff_x & 7;
                let tile_index = tile_col * 32 + tile_row;

                let (tile, color, opaque) = match self.profile.board {
                    BoardType::Snk68 => {
                        let t = self.fg_tile_offset
                            + u32::from(self.fg_videoram[2 * tile_index] & 0xFF);
                        let c = usize::from(self.fg_videoram[2 * tile_index + 1] & 0x07);
                        (t as usize, c, false)
                    }
                    BoardType::Searchar => {
                        let data = self.fg_videoram[2 * tile_index];
                        let t = usize::from(data & 0x07FF);
                        let c = usize::from((data & 0x7000) >> 12);
                        let force_layer0 = (data & 0x8000) != 0;
                        (t, c, force_layer0)
                    }
                };

                let pen = self.chars[(tile % self.chars_count) * 64 + fine_y * 8 + fine_x];
                if pen == 0 && !opaque {
                    continue;
                }
                let dst_off = fb_x * 4;
                row[dst_off..dst_off + 4]
                    .copy_from_slice(&self.palette[color * 16 + usize::from(pen)]);
            }
        }
    }
}

impl M68kBus for Snk68State {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x04_0000..=0x04_3FFF => self.wram[(a - 0x04_0000) as usize],
            0x30_0000..=0x33_FFFF if self.profile.board == BoardType::Searchar => {
                self.main_rom.get(0x40000 + (a - 0x30_0000) as usize).copied().unwrap_or(0xFF)
            }
            _ => {
                let w = self.read_word_internal(a & !1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
        }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.read_word_internal(addr, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.write_byte_internal(addr, val, at);
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write_word_internal(addr, val, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.irq1_pending { 1 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq1_pending { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 1 {
            self.irq1_pending = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xFF_FFFF;
        (0x00_0000..=0x04_3FFF).contains(&a)
            || (self.profile.board == BoardType::Searchar && (0x30_0000..=0x33_FFFF).contains(&a))
    }
}

/// Complete SNK 68000 (`snk68`) arcade board driver.
pub struct Snk68Board {
    rom_set: &'static RomSetDesc,
    main_cpu: M68kCpu,
    state: Snk68State,
    fb: Framebuffer,
    mixer: AudioMixer,
    audio_accum: u64,
    frame_count: u64,
}

impl Snk68Board {
    /// Builds an SNK 68000 board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let profile = GameProfile::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let upd_rom =
            if profile.has_upd { rom_set.require_region("upd")?.to_vec() } else { Vec::new() };

        let (chars, chars_count) = decode_snk68_chars(tiles_rom);
        let (sprites, sprites_count) = decode_snk68_sprites(sprites_rom, profile.bitswap_sprites);

        let state = Snk68State {
            profile,
            main_rom,
            chars,
            chars_count,
            sprites,
            sprites_count,
            pal_lut: AlphaPaletteLut::build(),
            wram: vec![0u8; 0x4000],
            fg_videoram: vec![0u16; 0x800],
            spriteram: vec![0u16; 0x4000],
            pal_raw: vec![0u16; PALETTE_ENTRIES],
            palette: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            flip_screen: false,
            sprite_flip_axis: false,
            fg_tile_offset: 0,
            invert_controls: 0,
            irq1_pending: false,
            rotary_pos: [0; 2],
            rotary_ccw_hold: [0; 2],
            rotary_cw_hold: [0; 2],
            audio_cpu: crate::z80::power_on(),
            audio: Snk68Audio::new(sound_rom, upd_rom, profile.has_upd),
            line_m68k_start: 0,
            line_z80_start: 0,
            input: FrameInput::default(),
            cfg: *config,
        };

        let mut board = Self {
            rom_set: rom_set.desc,
            main_cpu: M68kCpu::new(),
            state,
            fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_accum: 0,
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for Snk68Board {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.state.profile.has_upd {
            "MC68000 @ 9 MHz + Z80 @ 4 MHz + YM3812 @ 4 MHz + uPD7759 @ 640 kHz (256x224)"
                .to_owned()
        } else {
            "MC68000 @ 9 MHz + Z80 @ 4 MHz + YM3812 @ 4 MHz (256x224)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.update_rotary();
        self.state.audio.render_audio = render_audio;
        self.state.audio.ym_buf.clear();
        self.state.audio.upd_buf.clear();

        let pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        let m68k_per_line = (M68K_CYCLES_PER_LINE * pct / 100).max(16);

        for line in 0..TOTAL_LINES {
            if line == VIS_Y1 {
                self.state.irq1_pending = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let m68k_start = self.main_cpu.cycles();
            let z80_start = self.state.audio_cpu.cycles();
            self.state.line_m68k_start = m68k_start;
            self.state.line_z80_start = z80_start;

            let m68k_target = m68k_start.saturating_add(m68k_per_line);
            self.main_cpu.run(&mut self.state, m68k_target);

            if render_video && (VIS_Y0..VIS_Y1).contains(&line) {
                self.state.render_scanline(line, &mut self.fb);
            }

            let z80_target = z80_start.saturating_add(Z80_CYCLES_PER_LINE);
            if z80_target > self.state.audio_cpu.cycles() {
                self.state.audio_cpu.run(&mut self.state.audio, z80_target);
            }
            self.state.audio.sync_ym_to(self.state.audio_cpu.cycles());
            self.state.audio.step_upd_line();
        }

        self.audio_accum += u64::from(DEFAULT_SAMPLE_RATE) * FRAME_PIXELS;
        let out_frames = (self.audio_accum / PIXEL_CLOCK_HZ) as usize;
        self.audio_accum %= PIXEL_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            // MAME routes: YM3812 @ 1.0, uPD7759 @ 0.50.
            self.mixer.mix_resampled_mono(&self.state.audio.ym_buf, route(1.0, OPL));
            if self.state.profile.has_upd {
                self.mixer.mix_resampled_mono(&self.state.audio.upd_buf, route(0.50, UPD7759));
            }
        }
        let _ = self.mixer.finish_frame(false);
        self.frame_count += 1;
    }

    fn reset(&mut self) {
        self.state.reset();
        self.main_cpu.reset(&mut self.state);
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
        self.audio_accum = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.cfg = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        if self.state.profile.pow_sprite_tiles { 1020 } else { 300 }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SN68", 1, |io, _| {
            self.main_cpu.state(io);
            self.state.wram.state(io);
            self.state.fg_videoram.state(io);
            self.state.spriteram.state(io);
            self.state.pal_raw.state(io);
            self.state.flip_screen.state(io);
            self.state.sprite_flip_axis.state(io);
            self.state.fg_tile_offset.state(io);
            self.state.invert_controls.state(io);
            self.state.irq1_pending.state(io);
            self.state.rotary_pos.state(io);
            self.state.rotary_ccw_hold.state(io);
            self.state.rotary_cw_hold.state(io);
            self.state.audio_cpu.state(io);
            self.state.audio.state(io);
            self.state.line_m68k_start.state(io);
            self.state.line_z80_start.state(io);
            self.mixer.state(io);
            self.audio_accum.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            self.state.recompute_all_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }
}

#[cfg(test)]
mod tests {
    use cab_rom::{EmptyRomSource, Orientation, build_stored_zip, load_rom_set};

    use super::*;
    use crate::namco_snk::snk_mod::snk68_roms;

    #[test]
    fn snk68_manifest_registers_all_17_sets_with_expected_parents() {
        assert_eq!(snk68_roms::ROM_SETS.len(), 17);
        let parents: Vec<&str> = snk68_roms::ROM_SETS
            .iter()
            .filter(|s| s.parent.is_none())
            .map(|s| s.shortname)
            .collect();
        assert_eq!(parents, vec!["pow", "streetsm", "ikari3", "searchar"]);
        let clones = snk68_roms::ROM_SETS.iter().filter(|s| s.parent.is_some()).count();
        assert_eq!(clones, 13);

        for desc in snk68_roms::ROM_SETS {
            if desc.canonical_parent() == "searchar" {
                assert_eq!(desc.screen.orientation, Orientation::Rotate90);
            } else {
                assert_eq!(desc.screen.orientation, Orientation::Horizontal);
            }
        }
    }

    #[test]
    fn snk68_right_stick_maps_cardinal_directions_to_12_way_rotary() {
        assert_eq!(right_stick_to_rotary12(0, 0), None);
        assert_eq!(right_stick_to_rotary12(0, 32_000), Some(0)); // Up
        assert_eq!(right_stick_to_rotary12(-32_000, 0), Some(3)); // Left (CCW 90)
        assert_eq!(right_stick_to_rotary12(0, -32_000), Some(6)); // Down (180)
        assert_eq!(right_stick_to_rotary12(32_000, 0), Some(9)); // Right (CW 90)
    }

    #[test]
    fn snk68_rotary_hardware_encoding_matches_mame_bits() {
        let mut state = Snk68State {
            profile: GameProfile::from_shortname("searchar"),
            main_rom: vec![0; 0x80000],
            chars: Vec::new(),
            chars_count: 0,
            sprites: Vec::new(),
            sprites_count: 0,
            pal_lut: AlphaPaletteLut::build(),
            wram: vec![0; 0x4000],
            fg_videoram: vec![0; 0x800],
            spriteram: vec![0; 0x4000],
            pal_raw: vec![0; PALETTE_ENTRIES],
            palette: vec![[0, 0, 0, 0xFF]; PALETTE_ENTRIES],
            flip_screen: false,
            sprite_flip_axis: false,
            fg_tile_offset: 0,
            invert_controls: 0,
            irq1_pending: false,
            rotary_pos: [0, 9],
            rotary_ccw_hold: [0; 2],
            rotary_cw_hold: [0; 2],
            audio_cpu: crate::z80::power_on(),
            audio: Snk68Audio::new(vec![0; 0x10000], Vec::new(), false),
            line_m68k_start: 0,
            line_z80_start: 0,
            input: FrameInput::default(),
            cfg: DriverConfig::default(),
        };
        // P1 = 0 -> bit 8 cleared in rotary_1_r, P2 = 9 -> bit 13 cleared in rotary_lsb_r.
        assert_eq!(state.rotary_1_r(), 0xFE00);
        assert_eq!(state.rotary_2_r(), 0xFF00);
        assert_eq!(state.rotary_lsb_r(), 0xDF00);

        // L1 (BTN5) steps CCW (+1 mod 12), R1 (BTN6) steps CW (-1 mod 12).
        state.input.pads[0] = ArcadePad(ArcadePad::BTN5);
        state.update_rotary();
        assert_eq!(state.rotary_pos[0], 1);
        state.input.pads[0] = ArcadePad(ArcadePad::BTN6);
        state.update_rotary();
        assert_eq!(state.rotary_pos[0], 0);
        state.input.pads[0] = ArcadePad::default();
        state.update_rotary();
        state.input.pads[0] = ArcadePad(ArcadePad::BTN6);
        state.update_rotary();
        assert_eq!(state.rotary_pos[0], 11);
    }

    #[test]
    fn snk68_alpha_palette_decodes_full_white_and_dark_bit() {
        let lut = AlphaPaletteLut::build();
        // Max bright white (dark=0, r=31, g=31, b=31 -> 0x7FFF).
        assert_eq!(lut.decode(0x7FFF, 0), [255, 255, 255, 255]);
        // Pure black with dark bit (0x8000).
        assert_eq!(lut.decode(0x8000, 0), [0, 0, 0, 255]);
        // Dark white (0xFFFF) is slightly dimmer than 0x7FFF due to 8200 ohm pulldown.
        let dark_white = lut.decode(0xFFFF, 0);
        assert!(dark_white[0] < 255 && dark_white[0] > 235);
    }

    #[test]
    fn snk68_synthetic_board_steps_and_roundtrips_savestate() {
        let mut main_hi = vec![0u8; 0x20000];
        let mut main_lo = vec![0u8; 0x20000];
        let mut put_word = |addr: usize, w: u16| {
            let idx = addr >> 1;
            main_hi[idx] = (w >> 8) as u8;
            main_lo[idx] = w as u8;
        };
        put_word(0x00, 0x0004);
        put_word(0x02, 0x4000);
        put_word(0x04, 0x0000);
        put_word(0x06, 0x0010);
        put_word(0x10, 0x60FE); // BRA.S self

        let sound = vec![0x76u8; 0x10000];
        let tiles_a = vec![0x00u8; 0x08000];
        let tiles_b = vec![0x00u8; 0x08000];
        let spr = vec![0x00u8; 0x80000];
        let upd = vec![0x00u8; 0x10000];

        let zip = build_stored_zip(&[
            ("dg1ver1.j14", &main_hi),
            ("dg2ver1.l14", &main_lo),
            ("dg8.e25", &sound),
            ("dg9.l25", &tiles_a),
            ("dg10.m25", &tiles_b),
            ("pow8804_w50.4", &spr),
            ("pow8806_w52.6", &spr),
            ("pow8803_w49.3", &spr),
            ("pow8805_w51.5", &spr),
            ("dg7.d20", &upd),
        ]);
        let loaded = load_rom_set(snk68_roms::ROM_SETS[1], &zip, &EmptyRomSource)
            .expect("synthetic powa load");
        let mut board =
            Snk68Board::new(&loaded, &DriverConfig::default()).expect("synthetic powa board");

        board.step_frame(&FrameInput::default(), true, true);
        assert_eq!(board.video_frame().width, 256);
        assert_eq!(board.video_frame().height, 224);
        assert!(!board.audio_samples().is_empty());

        let mut save_io = StateIo::save();
        board.state(&mut save_io);
        assert!(save_io.failed().is_none());
        let blob = save_io.into_bytes();

        board.step_frame(&FrameInput::default(), true, true);
        let after_frame2 = board.video_frame().rgba.to_vec();

        let mut load_io = StateIo::load(blob);
        board.state(&mut load_io);
        assert!(load_io.failed().is_none());

        board.step_frame(&FrameInput::default(), true, true);
        assert_eq!(board.video_frame().rgba, after_frame2.as_slice());
    }

    #[test]
    fn snk68_upd7759_plays_standalone_phrase_with_leading_dummy_byte() {
        // Build a valid standalone uPD7759 voice ROM matching real SNK ROM layout:
        // header (last=0, sig=5A A5 69 55, ptr0=0x0004 -> byte 0x0008),
        // followed at 0x0008 by the 1-byte dummy preamble (0x00) and a variable ADPCM block.
        let mut upd_rom = vec![0u8; 0x100];
        upd_rom[0] = 0x00;
        upd_rom[1..5].copy_from_slice(&[0x5A, 0xA5, 0x69, 0x55]);
        upd_rom[5..7].copy_from_slice(&0x0004u16.to_be_bytes());
        upd_rom[0x08] = 0x00; // mandatory dummy byte at entry * 2
        upd_rom[0x09] = 0x80 | 0x13; // variable ADPCM, rate_div = 20 (8 kHz)
        upd_rom[0x0A] = 0x1F; // 32 nibbles (16 bytes)
        for b in &mut upd_rom[0x0B..0x1B] {
            *b = 0x6E; // alternating +6 / -6 nibbles
        }
        upd_rom[0x1B] = 0x00; // end of phrase

        let mut audio = Snk68Audio::new(vec![0x76; 0x10000], upd_rom, true);
        audio.render_audio = true;
        // Simulate SNK Z80 uPD7759 sequence: assert /RESET (0x00), release /RESET (0x80), start 0.
        let _ = audio.output(0x80, 0x00, 0);
        let _ = audio.output(0x80, 0x80, 100);
        let _ = audio.output(0x40, 0x00, 200);
        assert!(audio.upd.busy());

        for _ in 0..80 {
            audio.step_upd_line();
        }
        let peak = audio.upd_buf.iter().map(|&s| i32::from(s).abs()).max().unwrap_or(0);
        assert!(peak > 2_000, "expected audible uPD7759 SFX output, got peak={peak}");
    }
}
