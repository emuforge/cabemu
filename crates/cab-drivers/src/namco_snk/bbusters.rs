//! SNK Beast Busters (`bbusters`) arcade board driver.
//!
//! Hardware summary (from audited MAME `mame0289`: `src/mame/snk/bbusters.cpp`,
//! `src/mame/snk/snk_bbusters_spr.cpp`, `src/devices/machine/upd7004.cpp`, all `BSD-3-Clause`):
//! - Main CPU: Motorola 68000 @ 12 MHz (`VBlank` on IPL 6, uPD7004 ADC EOC on IPL 2).
//! - Sound CPU: Zilog Z80 @ 4 MHz (NMI on main latch write, `/INT` from YM2610 timers).
//! - Audio: Yamaha YM2610 (OPNB) @ 8 MHz (native stereo rate `8 MHz / 144 ~= 55,555.56 Hz`)
//!   with 512 KiB ADPCM-A and 512 KiB ADPCM-B sample ROMs.
//! - Input: NEC uPD7004 10-bit 8-channel ADC @ 4 MHz reading 3 mounted analog light guns
//!   (P1..P3 X/Y axes) plus cabinet fire, grenade, start, coin, and DIP ports.
//! - Storage: 256-byte 28C04 parallel EEPROM (`0x0F8000..=0x0F80FF`, low byte active).
//! - Video: `256 x 224` @ 60 Hz (`visarea 0..256, 16..240`), 2048-entry `RGBx_444` palette,
//!   8x8 text overlay, two 16x16 scrolling playfields (`128 x 32` column-major), and two
//!   double-buffered SNK scaling sprite banks with external 64 KiB scale-table ROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for SNK Beast Busters hardware.
pub const DRIVER_ID: &str = "bbusters";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;

const M68K_CLOCK_HZ: u64 = 12_000_000;
const Z80_CLOCK_HZ: u64 = 4_000_000;
const REFRESH_HZ: u64 = 60;
const M68K_CYCLES_PER_FRAME: u64 = M68K_CLOCK_HZ / REFRESH_HZ; // 200_000
const M68K_CYCLES_PER_SLICE: u64 = 2_000; // 100 slices/frame for tight M68k/Z80 sync
const Z80_CYCLES_PER_YM_SAMPLE: u64 = 72; // 4 MHz / 72 = 8 MHz / 144 = 55,555.56 Hz
const SAMPLES_PER_FRAME: usize = (DEFAULT_SAMPLE_RATE / REFRESH_HZ as u32) as usize; // 735

/// Per-set cabinet variant for DIP switch and coin-slot layouts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BbustersVariant {
    /// World / Japan 3-player cabinet (`bbusters`, `bbustersj`).
    World3P,
    /// US 3-player cabinet (`bbustersu`, `bbustersua`).
    Us3P,
    /// Japan 2-player cabinet (`bbustersja`).
    Japan2P,
}

impl BbustersVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "bbustersu" | "bbustersua" => Self::Us3P,
            "bbustersja" => Self::Japan2P,
            _ => Self::World3P,
        }
    }
}

/// Factory light-gun ADC calibration bounds (`min`, `center`, `max`) matching MAME `bbusters.cpp`.
/// Channel order: `[GUNY1, GUNX1, GUNY2, GUNX2, GUNY3, GUNX3]`.
const GUN_ADC_BOUNDS: [(u16, u16, u16); 6] = [
    (0x0E6, 0x1A6, 0x272), // Ch 0: P1 Y
    (0x136, 0x23A, 0x36A), // Ch 1: P1 X
    (0x146, 0x1F6, 0x2AA), // Ch 2: P2 Y
    (0x10E, 0x1DE, 0x2E2), // Ch 3: P2 X
    (0x16E, 0x21E, 0x2F6), // Ch 4: P3 Y
    (0x14E, 0x212, 0x33E), // Ch 5: P3 X
];

/// NEC uPD7004 10-bit 8-channel A/D converter state machine (clocked at 4 MHz = M68k / 3).
#[derive(Clone, Debug)]
struct Upd7004 {
    /// 0 = Idle, 1 = ConversionStart, 2 = ConversionDone.
    phase: u8,
    /// Clock division ratio (`1`, `2`, `4`, or `8`).
    div: u8,
    /// Output encoding (`false` = binary, `true` = 2s complement).
    code_2s: bool,
    /// Selected analog channel (`0..=7`).
    address: u8,
    /// 10-bit successive-approximation result register (`0..=0x3FF`).
    sar: u16,
    /// End-of-conversion output line.
    eoc: bool,
    /// Latched EOC flip-flop wired to 68000 IPL 2 (cleared on ADC read).
    eoc_ff: bool,
    /// Target M68000 cycle for the next ADC state transition (`u64::MAX` when idle).
    timer_target: u64,
}

impl Default for Upd7004 {
    fn default() -> Self {
        Self::new()
    }
}

impl Upd7004 {
    fn new() -> Self {
        Self {
            phase: 0,
            div: 1,
            code_2s: false,
            address: 0,
            sar: 0x3FF,
            eoc: false,
            eoc_ff: false,
            timer_target: u64::MAX,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn update(&mut self, m68k_at: u64, channels: &[u16; 6]) {
        while self.phase != 0 && m68k_at >= self.timer_target {
            match self.phase {
                1 => {
                    // Latch selected 10-bit analog channel; conversion takes 100 ADC clocks.
                    self.sar =
                        channels.get(usize::from(self.address)).copied().unwrap_or(0x3FF) & 0x3FF;
                    self.phase = 2;
                    // 100 clocks at (4 MHz / div) = 300 * div M68000 cycles at 12 MHz.
                    self.timer_target =
                        self.timer_target.saturating_add(300 * u64::from(self.div.max(1)));
                }
                2 => {
                    self.eoc = true;
                    self.eoc_ff = true;
                    self.phase = 0;
                    self.timer_target = u64::MAX;
                }
                _ => {
                    self.phase = 0;
                    self.timer_target = u64::MAX;
                }
            }
        }
    }

    fn read(&mut self, offset: u8, m68k_at: u64, channels: &[u16; 6]) -> u8 {
        self.update(m68k_at, channels);
        self.eoc_ff = false;
        match offset & 1 {
            0 => ((self.sar & 0x03) << 6) as u8,
            _ => ((self.sar >> 2) & 0xFF) as u8,
        }
    }

    fn write(&mut self, offset: u8, data: u8, m68k_at: u64, channels: &[u16; 6]) {
        self.update(m68k_at, channels);
        match offset & 1 {
            0 => {
                self.address = data & 0x07;
                self.eoc = false;
                self.phase = 1;
                // 1 ADC clock at (4 MHz / div) = 3 * div M68000 cycles.
                self.timer_target = m68k_at.saturating_add(3 * u64::from(self.div.max(1)));
            }
            _ => {
                self.div = 1u8 << (data & 0x03);
                self.code_2s = (data & 0x04) != 0;
            }
        }
    }

    fn next_irq_cycle(&self) -> u64 {
        match self.phase {
            1 => self.timer_target.saturating_add(300 * u64::from(self.div.max(1))),
            2 => self.timer_target,
            _ => u64::MAX,
        }
    }
}

impl Stateful for Upd7004 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"U704", 1, |io, _| {
            self.phase.state(io);
            self.div.state(io);
            self.code_2s.state(io);
            self.address.state(io);
            self.sar.state(io);
            self.eoc.state(io);
            self.eoc_ff.state(io);
            self.timer_target.state(io);
        });
    }
}

/// Decodes 8x8 4bpp packed MSB-first tiles (`gfx_8x8x4_packed_msb`).
fn decode_tx_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 32;
    let mut out = vec![0u8; tiles * 64];
    for (i, &b) in rom[..tiles * 32].iter().enumerate() {
        out[i * 2] = (b >> 4) & 0x0F;
        out[i * 2 + 1] = b & 0x0F;
    }
    out
}

/// Decodes 16x16 4bpp column-aligned 2x2 grouped packed MSB-first tiles
/// (`gfx_8x8x4_col_2x2_group_packed_msb`).
///
/// Layout per 128-byte tile:
/// - Bytes `0..64`: left 8 columns (`x = 0..7`), rows `0..15` (4 bytes/row, hi nibble first).
/// - Bytes `64..128`: right 8 columns (`x = 8..15`), rows `0..15` (4 bytes/row, hi nibble first).
fn decode_bg_tiles(rom: &[u8]) -> Vec<u8> {
    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let src_base = t * 128;
        let dst_base = t * 256;
        for y in 0..16 {
            let left_src = src_base + y * 4;
            let right_src = src_base + 64 + y * 4;
            let row_dst = dst_base + y * 16;
            for bx in 0..4 {
                let bl = rom[left_src + bx];
                out[row_dst + bx * 2] = (bl >> 4) & 0x0F;
                out[row_dst + bx * 2 + 1] = bl & 0x0F;
                let br = rom[right_src + bx];
                out[row_dst + 8 + bx * 2] = (br >> 4) & 0x0F;
                out[row_dst + 8 + bx * 2 + 1] = br & 0x0F;
            }
        }
    }
    out
}

/// Decodes SNK Beast Busters 16x16 4bpp sprite tiles (`snk_bbusters_spr.cpp` `spritelayout`).
fn decode_sprite_tiles(rom: &[u8]) -> Vec<u8> {
    const PLANE_OFFSETS: [usize; 4] = [0, 4, 8, 12];
    const X_OFFSETS: [usize; 16] =
        [0, 1, 2, 3, 16, 17, 18, 19, 256, 257, 258, 259, 272, 273, 274, 275];
    const Y_OFFSETS: [usize; 16] =
        [0, 32, 64, 96, 128, 160, 192, 224, 512, 544, 576, 608, 640, 672, 704, 736];

    let tiles = rom.len() / 128;
    let mut out = vec![0u8; tiles * 256];
    for t in 0..tiles {
        let tile_bit_base = t * 1024;
        let dst_base = t * 256;
        for (y, &y_off) in Y_OFFSETS.iter().enumerate() {
            let row_dst = dst_base + y * 16;
            for (x, &x_off) in X_OFFSETS.iter().enumerate() {
                let px_base = tile_bit_base + y_off + x_off;
                let mut pen = 0u8;
                for &p_off in &PLANE_OFFSETS {
                    let bit_pos = px_base + p_off;
                    let byte = rom[bit_pos >> 3];
                    let bit = (byte >> (7 - (bit_pos & 7))) & 1;
                    pen = (pen << 1) | bit;
                }
                out[row_dst + x] = pen;
            }
        }
    }
    out
}

/// Maps a normalized `[0.0, 1.0]` coordinate through a `(min, center, max)` ADC curve.
fn map_gun_adc(norm: f32, bounds: (u16, u16, u16)) -> u16 {
    let t = norm.clamp(0.0, 1.0);
    let (min_v, mid_v, max_v) = (f32::from(bounds.0), f32::from(bounds.1), f32::from(bounds.2));
    let val = if t <= 0.5 {
        min_v + (mid_v - min_v) * (t * 2.0)
    } else {
        mid_v + (max_v - mid_v) * ((t - 0.5) * 2.0)
    };
    (val.round() as i32).clamp(0, 0x3FF) as u16
}

/// Internal hardware state for Beast Busters.
struct BbustersState {
    rom_set: &'static RomSetDesc,
    variant: BbustersVariant,
    config: DriverConfig,

    // ROM data (immutable after creation).
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcm_a_rom: Vec<u8>,
    adpcm_b_rom: Vec<u8>,
    tx_tiles: Vec<u8>,
    bg1_tiles: Vec<u8>,
    bg2_tiles: Vec<u8>,
    spr_tiles: [Vec<u8>; 2],
    scale_tables: [Vec<u8>; 2],

    // Main 68000 RAM and video RAM.
    work_ram: Vec<u8>,            // 0x080000..=0x08FFFF (64 KiB)
    tx_vram: Vec<u16>,            // 0x090000..=0x090FFF (2048 words)
    spriteram: [Vec<u16>; 2],     // 0x0A0000..=0x0A0FFF, 0x0A8000..=0x0A8FFF (2048 words each)
    spriteram_buf: [Vec<u16>; 2], // VBlank double-buffered copies
    spr_extra_ram: [Vec<u8>; 2],  // 0x0A1000..=0x0A7FFF, 0x0A9000..=0x0AFFFF (28 KiB each)
    pf_vram: [Vec<u16>; 2],       // 0x0B0000..=0x0B1FFF, 0x0B2000..=0x0B3FFF (4096 words each)
    pf_extra_ram: Vec<u8>,        // 0x0B4000..=0x0B5FFF (8 KiB)
    pf_scroll: [[u16; 2]; 2],     // [layer][x, y]
    palette_ram: Vec<u16>,        // 0x0D0000..=0x0D0FFF (2048 words)
    palette_rgba: Vec<[u8; 4]>,   // 2048 RGBA8888 entries
    eeprom: [u8; 128],            // 28C04 parallel EEPROM (128 word slots, low byte active)
    gun_recoil: u8,               // 3-bit recoil solenoid output
    coin_counters: u8,            // 2-bit coin counter output

    // Interrupt and ADC state.
    irq6_pending: bool,
    adc: Upd7004,
    gun_norm_x: [f32; 3],
    gun_norm_y: [f32; 3],
    adc_channels: [u16; 6],

    // Sound subsystem (Z80 + YM2610).
    z80_ram: Vec<u8>, // 0xF000..=0xF7FF (2 KiB)
    soundlatch_main_to_snd: u8,
    soundlatch_snd_to_main: u8,
    z80_nmi_pending: bool,
    ym2610: Ym2610,
    last_z80_audio_cycle: u64,
    ym_cycle_rem: u64,
    ym_stereo_buf: Vec<i16>,
    render_audio: bool,

    // Active frame input snapshot.
    input: FrameInput,
    frame_count: u64,
}

impl BbustersState {
    fn new(rom_set: &LoadedRomSet, config: DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let tx_raw = rom_set.require_region("tx_tiles")?;
        let spr1_raw = rom_set.require_region("sprites1")?;
        let spr2_raw = rom_set.require_region("sprites2")?;
        let bg1_raw = rom_set.require_region("bg1_tiles")?;
        let bg2_raw = rom_set.require_region("bg2_tiles")?;
        let scale1 = rom_set.require_region("sprites1:scale_table")?.to_vec();
        let scale2 = rom_set.require_region("sprites2:scale_table")?.to_vec();
        let adpcm_a_rom = rom_set.require_region("ymsnd:adpcma")?.to_vec();
        let adpcm_b_rom = rom_set.require_region("ymsnd:adpcmb")?.to_vec();

        let variant = BbustersVariant::from_shortname(rom_set.desc.shortname);

        Ok(Self {
            rom_set: rom_set.desc,
            variant,
            config,
            main_rom,
            audio_rom,
            adpcm_a_rom,
            adpcm_b_rom,
            tx_tiles: decode_tx_tiles(tx_raw),
            bg1_tiles: decode_bg_tiles(bg1_raw),
            bg2_tiles: decode_bg_tiles(bg2_raw),
            spr_tiles: [decode_sprite_tiles(spr1_raw), decode_sprite_tiles(spr2_raw)],
            scale_tables: [scale1, scale2],
            work_ram: vec![0; 0x10000],
            tx_vram: vec![0; 0x800],
            spriteram: [vec![0; 0x800], vec![0; 0x800]],
            spriteram_buf: [vec![0; 0x800], vec![0; 0x800]],
            spr_extra_ram: [vec![0; 0x7000], vec![0; 0x7000]],
            pf_vram: [vec![0; 0x1000], vec![0; 0x1000]],
            pf_extra_ram: vec![0; 0x2000],
            pf_scroll: [[0; 2]; 2],
            palette_ram: vec![0; 2048],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 2048],
            eeprom: [0xFF; 128],
            gun_recoil: 0,
            coin_counters: 0,
            irq6_pending: false,
            adc: Upd7004::new(),
            gun_norm_x: [0.5; 3],
            gun_norm_y: [0.5; 3],
            adc_channels: [0x1A6, 0x23A, 0x1F6, 0x1DE, 0x21E, 0x212],
            z80_ram: vec![0; 0x800],
            soundlatch_main_to_snd: 0,
            soundlatch_snd_to_main: 0,
            z80_nmi_pending: false,
            ym2610: Ym2610::new(),
            last_z80_audio_cycle: 0,
            ym_cycle_rem: 0,
            ym_stereo_buf: Vec::with_capacity(2048),
            render_audio: true,
            input: FrameInput::default(),
            frame_count: 0,
        })
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.tx_vram.fill(0);
        for i in 0..2 {
            self.spriteram[i].fill(0);
            self.spriteram_buf[i].fill(0);
            self.spr_extra_ram[i].fill(0);
            self.pf_vram[i].fill(0);
        }
        self.pf_extra_ram.fill(0);
        self.pf_scroll = [[0; 2]; 2];
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.gun_recoil = 0;
        self.coin_counters = 0;
        self.irq6_pending = false;
        self.adc.reset();
        self.gun_norm_x = [0.5; 3];
        self.gun_norm_y = [0.5; 3];
        self.refresh_adc_channels();
        self.z80_ram.fill(0);
        self.soundlatch_main_to_snd = 0;
        self.soundlatch_snd_to_main = 0;
        self.z80_nmi_pending = false;
        self.ym2610.reset();
        self.last_z80_audio_cycle = 0;
        self.ym_cycle_rem = 0;
        self.ym_stereo_buf.clear();
        self.frame_count = 0;
    }

    fn rebuild_palette(&mut self) {
        for (i, &word) in self.palette_ram.iter().enumerate() {
            let r = ((word >> 12) & 0x0F) as u8;
            let g = ((word >> 8) & 0x0F) as u8;
            let b = ((word >> 4) & 0x0F) as u8;
            self.palette_rgba[i] = [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF];
        }
    }

    fn write_palette_word(&mut self, index: usize, word: u16) {
        if let Some(slot) = self.palette_ram.get_mut(index) {
            *slot = word;
            let r = ((word >> 12) & 0x0F) as u8;
            let g = ((word >> 8) & 0x0F) as u8;
            let b = ((word >> 4) & 0x0F) as u8;
            self.palette_rgba[index] = [(r << 4) | r, (g << 4) | g, (b << 4) | b, 0xFF];
        }
    }

    /// Updates P1..P3 lightgun cursor positions from mouse/pointer, dual analog sticks, and D-pad.
    fn update_gun_cursors(&mut self) {
        let sens = (f32::from(self.config.analog_sensitivity_pct.clamp(25, 300)) / 100.0) * 0.025;
        for p in 0..3 {
            if p == 0 && self.input.pointer.on_screen {
                self.gun_norm_x[0] = self.input.pointer.x.clamp(0.0, 1.0);
                self.gun_norm_y[0] = self.input.pointer.y.clamp(0.0, 1.0);
            } else {
                let ax = self.input.axes[p];
                let lx = i32::from(ax[0]);
                let ly = i32::from(ax[1]);
                let rx = i32::from(ax[2]);
                let ry = i32::from(ax[3]);
                let l_mag = lx.abs().max(ly.abs());
                let r_mag = rx.abs().max(ry.abs());
                let (sx, sy, mag) = if r_mag > l_mag { (rx, ry, r_mag) } else { (lx, ly, l_mag) };

                if mag > 1024 {
                    // Direct potentiometer aim: +X = right, +Y = up (mapped to screen top 0.0).
                    self.gun_norm_x[p] = ((sx + 32767) as f32 / 65534.0).clamp(0.0, 1.0);
                    self.gun_norm_y[p] = ((32767 - sy) as f32 / 65534.0).clamp(0.0, 1.0);
                } else {
                    let pad = self.input.pads[p];
                    if pad.has(ArcadePad::LEFT) {
                        self.gun_norm_x[p] = (self.gun_norm_x[p] - sens).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::RIGHT) {
                        self.gun_norm_x[p] = (self.gun_norm_x[p] + sens).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::UP) {
                        self.gun_norm_y[p] = (self.gun_norm_y[p] - sens).clamp(0.0, 1.0);
                    }
                    if pad.has(ArcadePad::DOWN) {
                        self.gun_norm_y[p] = (self.gun_norm_y[p] + sens).clamp(0.0, 1.0);
                    }
                }
            }
        }
        self.refresh_adc_channels();
    }

    fn refresh_adc_channels(&mut self) {
        self.adc_channels[0] = map_gun_adc(self.gun_norm_y[0], GUN_ADC_BOUNDS[0]);
        self.adc_channels[1] = map_gun_adc(self.gun_norm_x[0], GUN_ADC_BOUNDS[1]);
        self.adc_channels[2] = map_gun_adc(self.gun_norm_y[1], GUN_ADC_BOUNDS[2]);
        self.adc_channels[3] = map_gun_adc(self.gun_norm_x[1], GUN_ADC_BOUNDS[3]);
        if self.variant == BbustersVariant::Japan2P {
            self.adc_channels[4] = 0;
            self.adc_channels[5] = 0;
        } else {
            self.adc_channels[4] = map_gun_adc(self.gun_norm_y[2], GUN_ADC_BOUNDS[4]);
            self.adc_channels[5] = map_gun_adc(self.gun_norm_x[2], GUN_ADC_BOUNDS[5]);
        }
    }

    fn dsw1_byte(&self) -> u8 {
        let mut dsw = if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if self.config.free_play && self.variant == BbustersVariant::Us3P {
            // US sets: bits 5..3 == 0x00 selects Free Play.
            dsw &= !0x38;
        }
        dsw
    }

    fn dsw2_byte(&self) -> u8 {
        let default_dsw2 = match self.variant {
            BbustersVariant::Us3P => 0xFC, // Normal difficulty = 0x00 on US sets
            BbustersVariant::World3P | BbustersVariant::Japan2P => 0xFF, // Normal = 0x03
        };
        let mut dsw = if self.input.dip_b != 0 {
            self.input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            default_dsw2
        };
        if self.config.difficulty != Difficulty::Default {
            let bits = match (self.variant, self.config.difficulty) {
                (BbustersVariant::Us3P, Difficulty::Easiest | Difficulty::Easy) => 0x01,
                (BbustersVariant::Us3P, Difficulty::Normal) => 0x00,
                (BbustersVariant::Us3P, Difficulty::Hard) => 0x03,
                (BbustersVariant::Us3P, Difficulty::Hardest) => 0x02,
                (_, Difficulty::Easiest | Difficulty::Easy) => 0x02,
                (_, Difficulty::Normal) => 0x03,
                (_, Difficulty::Hard) => 0x01,
                (_, Difficulty::Hardest) => 0x00,
                (_, Difficulty::Default) => dsw & 0x03,
            };
            dsw = (dsw & !0x03) | bits;
        }
        if self.input.service_active || self.input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x80;
        }
        dsw
    }

    fn coins_byte(&self) -> u8 {
        let mut v = 0xFFu8;
        let individual = self.variant == BbustersVariant::World3P && (self.dsw1_byte() & 0x80) == 0;
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            if individual {
                v &= !0x04; // COIN3 = P2 Coin A
            } else {
                v &= !0x02; // COIN2
            }
        }
        if self.variant != BbustersVariant::Japan2P && self.input.pads[2].has(ArcadePad::COIN) {
            if individual {
                v &= !0x10; // COIN5 = P3 Coin A
            } else if self.variant == BbustersVariant::Us3P {
                v &= !0x04; // COIN3
            } else {
                v &= !0x01; // Common slot
            }
        }
        if self.input.pads[0].has(ArcadePad::SERVICE)
            || self.input.pads[1].has(ArcadePad::SERVICE)
            || self.input.pads[2].has(ArcadePad::SERVICE)
        {
            v &= !0x40;
        }
        v
    }

    fn player_fire(&self, p: usize) -> bool {
        let pad = self.input.pads[p];
        let r2 = self.input.triggers[p][1] > 32;
        pad.has(ArcadePad::BTN1) || r2 || (p == 0 && self.input.pointer.left)
    }

    fn player_grenade(&self, p: usize) -> bool {
        let pad = self.input.pads[p];
        let l2 = self.input.triggers[p][0] > 32;
        pad.has(ArcadePad::BTN2) || l2 || (p == 0 && self.input.pointer.right)
    }

    fn in0_byte(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::START) {
            v &= !0x01;
        }
        if self.player_fire(0) {
            v &= !0x02;
        }
        if self.player_grenade(0) {
            v &= !0x04;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x10;
        }
        if self.player_fire(1) {
            v &= !0x20;
        }
        if self.player_grenade(1) {
            v &= !0x40;
        }
        v
    }

    fn in1_byte(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.variant == BbustersVariant::Japan2P {
            return v;
        }
        if self.input.pads[2].has(ArcadePad::START) {
            v &= !0x01;
        }
        if self.player_fire(2) {
            v &= !0x02;
        }
        if self.player_grenade(2) {
            v &= !0x04;
        }
        v
    }

    fn read_m68k_word(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x00_0000..=0x07_FFFE => {
                let idx = a as usize;
                let hi = self.main_rom.get(idx).copied().unwrap_or(0);
                let lo = self.main_rom.get(idx + 1).copied().unwrap_or(0);
                u16::from_be_bytes([hi, lo])
            }
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                u16::from_be_bytes([self.work_ram[idx], self.work_ram[idx + 1]])
            }
            0x09_0000..=0x09_0FFE => self.tx_vram[((a - 0x09_0000) >> 1) as usize],
            0x0A_0000..=0x0A_0FFE => self.spriteram[0][((a - 0x0A_0000) >> 1) as usize],
            0x0A_1000..=0x0A_7FFE => {
                let idx = (a - 0x0A_1000) as usize;
                u16::from_be_bytes([self.spr_extra_ram[0][idx], self.spr_extra_ram[0][idx + 1]])
            }
            0x0A_8000..=0x0A_8FFE => self.spriteram[1][((a - 0x0A_8000) >> 1) as usize],
            0x0A_9000..=0x0A_FFFE => {
                let idx = (a - 0x0A_9000) as usize;
                u16::from_be_bytes([self.spr_extra_ram[1][idx], self.spr_extra_ram[1][idx + 1]])
            }
            0x0B_0000..=0x0B_1FFE => self.pf_vram[0][((a - 0x0B_0000) >> 1) as usize],
            0x0B_2000..=0x0B_3FFE => self.pf_vram[1][((a - 0x0B_2000) >> 1) as usize],
            0x0B_4000..=0x0B_5FFE => {
                let idx = (a - 0x0B_4000) as usize;
                u16::from_be_bytes([self.pf_extra_ram[idx], self.pf_extra_ram[idx + 1]])
            }
            0x0D_0000..=0x0D_0FFE => self.palette_ram[((a - 0x0D_0000) >> 1) as usize],
            0x0E_0000 => 0xFF00 | u16::from(self.coins_byte()),
            0x0E_0002 => 0xFF00 | u16::from(self.in0_byte()),
            0x0E_0004 => 0xFF00 | u16::from(self.in1_byte()),
            0x0E_0008 => 0xFF00 | u16::from(self.dsw1_byte()),
            0x0E_000A => 0xFF00 | u16::from(self.dsw2_byte()),
            0x0E_0018 => 0xFF00 | u16::from(self.soundlatch_snd_to_main),
            0x0E_8000..=0x0E_8002 => {
                let offset = ((a - 0x0E_8000) >> 1) as u8;
                let data = self.adc.read(offset, at, &self.adc_channels);
                0xFF00 | u16::from(data)
            }
            0x0F_8000..=0x0F_80FE => {
                let offset = ((a - 0x0F_8000) >> 1) as usize;
                0xFF00 | u16::from(self.eeprom[offset])
            }
            _ => 0xFFFF,
        }
    }

    fn write_m68k_word(&mut self, addr: u32, data: u16, mask: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x08_0000..=0x08_FFFE => {
                let idx = (a - 0x08_0000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[idx + 1] = data as u8;
                }
            }
            0x09_0000..=0x09_0FFE => {
                let idx = ((a - 0x09_0000) >> 1) as usize;
                self.tx_vram[idx] = (self.tx_vram[idx] & !mask) | (data & mask);
            }
            0x0A_0000..=0x0A_0FFE => {
                let idx = ((a - 0x0A_0000) >> 1) as usize;
                self.spriteram[0][idx] = (self.spriteram[0][idx] & !mask) | (data & mask);
            }
            0x0A_1000..=0x0A_7FFE => {
                let idx = (a - 0x0A_1000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.spr_extra_ram[0][idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.spr_extra_ram[0][idx + 1] = data as u8;
                }
            }
            0x0A_8000..=0x0A_8FFE => {
                let idx = ((a - 0x0A_8000) >> 1) as usize;
                self.spriteram[1][idx] = (self.spriteram[1][idx] & !mask) | (data & mask);
            }
            0x0A_9000..=0x0A_FFFE => {
                let idx = (a - 0x0A_9000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.spr_extra_ram[1][idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.spr_extra_ram[1][idx + 1] = data as u8;
                }
            }
            0x0B_0000..=0x0B_1FFE => {
                let idx = ((a - 0x0B_0000) >> 1) as usize;
                self.pf_vram[0][idx] = (self.pf_vram[0][idx] & !mask) | (data & mask);
            }
            0x0B_2000..=0x0B_3FFE => {
                let idx = ((a - 0x0B_2000) >> 1) as usize;
                self.pf_vram[1][idx] = (self.pf_vram[1][idx] & !mask) | (data & mask);
            }
            0x0B_4000..=0x0B_5FFE => {
                let idx = (a - 0x0B_4000) as usize;
                if (mask & 0xFF00) != 0 {
                    self.pf_extra_ram[idx] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.pf_extra_ram[idx + 1] = data as u8;
                }
            }
            0x0B_8000..=0x0B_8002 => {
                let reg = ((a - 0x0B_8000) >> 1) as usize;
                self.pf_scroll[0][reg] = (self.pf_scroll[0][reg] & !mask) | (data & mask);
            }
            0x0B_8008..=0x0B_800A => {
                let reg = ((a - 0x0B_8008) >> 1) as usize;
                self.pf_scroll[1][reg] = (self.pf_scroll[1][reg] & !mask) | (data & mask);
            }
            0x0D_0000..=0x0D_0FFE => {
                let idx = ((a - 0x0D_0000) >> 1) as usize;
                let merged = (self.palette_ram[idx] & !mask) | (data & mask);
                self.write_palette_word(idx, merged);
            }
            0x0E_8000..=0x0E_8002 if (mask & 0x00FF) != 0 => {
                let offset = ((a - 0x0E_8000) >> 1) as u8;
                self.adc.write(offset, data as u8, at, &self.adc_channels);
            }
            0x0F_0000 => {
                let byte = if (mask & 0x00FF) != 0 { data as u8 } else { (data >> 8) as u8 };
                self.coin_counters = byte & 0x03;
            }
            0x0F_0008 => {
                self.gun_recoil = (data as u8) & 0x07;
            }
            0x0F_0018 if (mask & 0x00FF) != 0 => {
                self.soundlatch_main_to_snd = data as u8;
                self.z80_nmi_pending = true;
            }
            0x0F_8000..=0x0F_80FE if (mask & 0x00FF) != 0 => {
                let offset = ((a - 0x0F_8000) >> 1) as usize;
                self.eeprom[offset] = data as u8;
            }
            _ => {}
        }
    }

    fn catch_up_ym2610(&mut self, z80_at: u64) {
        if z80_at <= self.last_z80_audio_cycle {
            return;
        }
        let dz = z80_at - self.last_z80_audio_cycle;
        self.last_z80_audio_cycle = z80_at;

        let total = self.ym_cycle_rem + dz;
        let samples = (total / Z80_CYCLES_PER_YM_SAMPLE) as u32;
        self.ym_cycle_rem = total % Z80_CYCLES_PER_YM_SAMPLE;

        if samples == 0 {
            return;
        }
        if !self.render_audio {
            self.ym2610.step_timers_only(samples);
        } else {
            for _ in 0..samples {
                let (l, r) = self.ym2610.step_sample(&self.adpcm_a_rom, &self.adpcm_b_rom);
                self.ym_stereo_buf.push(l);
                self.ym_stereo_buf.push(r);
            }
        }
    }
}

struct BbustersM68kBus<'a>(&'a mut BbustersState);

impl M68kBus for BbustersM68kBus<'_> {
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let w = self.0.read_m68k_word(addr & !1, at);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        self.0.read_m68k_word(addr, at)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        if (addr & 1) == 0 {
            self.0.write_m68k_word(addr & !1, u16::from(val) << 8, 0xFF00, at);
        } else {
            self.0.write_m68k_word(addr & !1, u16::from(val), 0x00FF, at);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.0.write_m68k_word(addr, val, 0xFFFF, at);
    }

    fn ipl(&mut self, at: u64) -> u8 {
        self.0.adc.update(at, &self.0.adc_channels);
        if self.0.irq6_pending {
            6
        } else if self.0.adc.eoc_ff {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.0.adc.update(at, &self.0.adc_channels);
        if self.0.irq6_pending || self.0.adc.eoc_ff { at } else { self.0.adc.next_irq_cycle() }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 6 {
            self.0.irq6_pending = false;
        }
        None
    }
}

struct BbustersZ80Bus<'a>(&'a mut BbustersState);

impl Z80Bus for BbustersZ80Bus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.0.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.0.z80_ram[usize::from(address - 0xF000)],
            0xF800 => self.0.soundlatch_main_to_snd,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xF000..=0xF7FF => self.0.z80_ram[usize::from(address - 0xF000)] = value,
            0xF800 => self.0.soundlatch_snd_to_main = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x03 => {
                self.0.catch_up_ym2610(at);
                self.0.ym2610.read_port((port & 3) as u8)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        if (port & 0xFF) <= 0x03 {
            self.0.catch_up_ym2610(at);
            self.0.ym2610.write_port((port & 3) as u8, value);
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.0.catch_up_ym2610(at);
        self.0.ym2610.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        at
    }

    fn nmi(&mut self, _at: u64) -> bool {
        let pending = self.0.z80_nmi_pending;
        self.0.z80_nmi_pending = false;
        pending
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.0.z80_nmi_pending { at } else { u64::MAX }
    }
}

/// Renders one SNK Beast Busters sprite chip bank into an indexed `256 x 224` buffer.
fn render_sprite_bank(sprram: &[u16], tiles: &[u8], scale_table: &[u8], dst: &mut [u16]) {
    dst.fill(0xFFFF);
    let num_tiles = tiles.len() / 256;
    if num_tiles == 0 || scale_table.len() < 0x10000 {
        return;
    }

    for offs in (0..0x800).step_by(4) {
        let raw_attr = sprram[offs];
        let raw_sprite = sprram[offs + 1];

        if matches!(raw_attr, 0x00F7 | 0xFFFF | 0x43F9)
            && matches!(raw_sprite, 0x3FFF | 0xFFFF | 0x0001)
        {
            continue;
        }

        let mut y = i32::from(sprram[offs + 3] as i16);
        let mut x = i32::from(sprram[offs + 2]);
        if (x & 0x200) != 0 {
            x = -(0x100 - (x & 0xFF));
        }
        if !(-256..=320).contains(&y) {
            y &= 0x1FF;
        }

        let block = ((raw_attr >> 8) & 0x03) as usize;
        let fy = (raw_attr & 0x0400) != 0;
        let fx = (raw_attr & 0x0800) != 0;
        let color = ((raw_attr >> 12) & 0x0F) << 4;
        let sprite = usize::from(raw_sprite & 0x3FFF);

        let (size, base_table, scale): (usize, usize, usize) = match block {
            0 => (16, 0x387F, usize::from(raw_attr & 0x07)),
            1 => (32, 0x707F, usize::from(raw_attr & 0x0F)),
            2 => (64, 0xA07F, usize::from(raw_attr & 0x1F)),
            _ => (128, 0xC07F, usize::from(raw_attr & 0x3F)),
        };

        let mut line_count = size - scale;
        let mut table_idx = base_table + 0x80 * scale;
        let xinc = ((line_count as u32) * 0x10000) / (size as u32);
        let ex = line_count as i32;
        let mut dy = y;

        while line_count > 0 {
            if (VIS_Y0..VIS_Y0 + SCREEN_H as i32).contains(&dy) {
                let mut srcline = scale_table[table_idx & 0xFFFF];
                if !fy {
                    srcline = (size as u8).wrapping_sub(srcline).wrapping_sub(1);
                }
                let sy_i = usize::from(srcline);
                let dst_row = ((dy - VIS_Y0) as usize) * (SCREEN_W as usize);

                let mut x_index: i32 = if fx { (ex - 1) * 0x10000 } else { 0 };
                let mut src_row_off = 0usize;

                for sx in 0..size {
                    if (sx & 0x0F) == 0 {
                        let mut code = 0usize;
                        if block >= 1 {
                            if (sy_i & 0x10) != 0 {
                                code += 2;
                            }
                            if (sx & 0x10) != 0 {
                                code += 1;
                            }
                        }
                        if block >= 2 {
                            if (sy_i & 0x20) != 0 {
                                code += 8;
                            }
                            if (sx & 0x20) != 0 {
                                code += 4;
                            }
                        }
                        if block >= 3 {
                            if (sy_i & 0x40) != 0 {
                                code += 32;
                            }
                            if (sx & 0x40) != 0 {
                                code += 16;
                            }
                        }
                        let tile_idx = (sprite + code) % num_tiles;
                        src_row_off = tile_idx * 256 + (sy_i & 0x0F) * 16;
                    }

                    let pixel = tiles[src_row_off + (sx & 0x0F)];
                    if pixel != 0x0F {
                        let dst_x = ((x + (x_index >> 16)) & 0x1FF) as usize;
                        if dst_x < SCREEN_W as usize {
                            dst[dst_row + dst_x] = color | u16::from(pixel);
                        }
                    }

                    if fx {
                        x_index -= xinc as i32;
                    } else {
                        x_index += xinc as i32;
                    }
                }
            }

            dy += 1;
            table_idx = table_idx.wrapping_sub(1);
            line_count -= 1;
        }
    }
}

/// Complete SNK Beast Busters arcade board driver.
pub struct BbustersBoard {
    main_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    state: BbustersState,
    fb: Framebuffer,
    sprite_buf: [Vec<u16>; 2],
    indexed_fb: Vec<u16>,
    mixer: AudioMixer,
}

impl BbustersBoard {
    /// Creates a new Beast Busters board from a validated ROM set and configuration.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let state = BbustersState::new(rom_set, *config)?;
        let pixels = (SCREEN_W * SCREEN_H) as usize;
        let mut board = Self {
            main_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            state,
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            sprite_buf: [vec![0xFFFF; pixels], vec![0xFFFF; pixels]],
            indexed_fb: vec![0; pixels],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        board.reset();
        Ok(board)
    }

    fn render_pf(&mut self, layer: usize, palette_base: u16, transparent: bool) {
        let tiles = if layer == 0 { &self.state.bg1_tiles } else { &self.state.bg2_tiles };
        let num_tiles = tiles.len() / 256;
        if num_tiles == 0 {
            return;
        }
        let vram = &self.state.pf_vram[layer];
        let scrollx = usize::from(self.state.pf_scroll[layer][0]);
        let scrolly = usize::from(self.state.pf_scroll[layer][1]);

        for fb_y in 0..SCREEN_H as usize {
            let map_y = (fb_y + VIS_Y0 as usize + scrolly) & 0x1FF;
            let tile_row = map_y >> 4;
            let py = map_y & 0x0F;
            let row_dst = fb_y * (SCREEN_W as usize);

            for fb_x in 0..SCREEN_W as usize {
                let map_x = (fb_x + scrollx) & 0x7FF;
                let tile_col = map_x >> 4;
                let px = map_x & 0x0F;
                // TILEMAP_SCAN_COLS: 128 cols x 32 rows.
                let entry = vram[(tile_col << 5) | tile_row];
                let code = usize::from(entry & 0x0FFF) % num_tiles;
                let color = (entry >> 12) & 0x0F;
                let pen = tiles[code * 256 + py * 16 + px];
                if !transparent || pen != 0x0F {
                    self.indexed_fb[row_dst + fb_x] = palette_base + (color << 4) + u16::from(pen);
                }
            }
        }
    }

    fn render_tx(&mut self) {
        let num_tiles = self.state.tx_tiles.len() / 64;
        if num_tiles == 0 {
            return;
        }
        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let tile_row = sy >> 3;
            let py = sy & 7;
            let row_dst = fb_y * (SCREEN_W as usize);

            for fb_x in 0..SCREEN_W as usize {
                let tile_col = fb_x >> 3;
                let px = fb_x & 7;
                let entry = self.state.tx_vram[(tile_row << 5) | tile_col];
                let code = usize::from(entry & 0x0FFF) % num_tiles;
                let color = (entry >> 12) & 0x0F;
                let pen = self.state.tx_tiles[code * 64 + py * 8 + px];
                if pen != 0x0F {
                    self.indexed_fb[row_dst + fb_x] = (color << 4) + u16::from(pen);
                }
            }
        }
    }

    fn render_frame(&mut self) {
        render_sprite_bank(
            &self.state.spriteram_buf[1],
            &self.state.spr_tiles[1],
            &self.state.scale_tables[1],
            &mut self.sprite_buf[1],
        );
        render_sprite_bank(
            &self.state.spriteram_buf[0],
            &self.state.spr_tiles[0],
            &self.state.scale_tables[0],
            &mut self.sprite_buf[0],
        );

        // Layer 1: BG2 playfield (opaque, palette base 1280).
        self.render_pf(1, 1280, false);

        // Layer 2: Sprite bank 2 low-priority palettes 0xC..=0xF (palette base 512).
        for (dst, &src) in self.indexed_fb.iter_mut().zip(self.sprite_buf[1].iter()) {
            if (src & 0x0F) != 0x0F && (src & 0xC0) == 0xC0 {
                *dst = src + 512;
            }
        }

        // Layer 3: BG1 playfield (transparent pen 15, palette base 768).
        self.render_pf(0, 768, true);

        // Layer 4: Sprite bank 2 high-priority palettes 0x0..=0xB (palette base 512).
        for (dst, &src) in self.indexed_fb.iter_mut().zip(self.sprite_buf[1].iter()) {
            if (src & 0x0F) != 0x0F && (src & 0xC0) != 0xC0 {
                *dst = src + 512;
            }
        }

        // Layer 5: Sprite bank 1 (palette base 256).
        for (dst, &src) in self.indexed_fb.iter_mut().zip(self.sprite_buf[0].iter()) {
            if (src & 0x0F) != 0x0F {
                *dst = src + 256;
            }
        }

        // Layer 6: Text overlay (transparent pen 15, palette base 0).
        self.render_tx();

        // Blit indexed pixels through the 2048-entry RGBx_444 palette.
        let rgba = self.fb.rgba_mut();
        for (i, &pen) in self.indexed_fb.iter().enumerate() {
            let color = self.state.palette_rgba[usize::from(pen & 0x7FF)];
            let base = i * 4;
            rgba[base..base + 4].copy_from_slice(&color);
        }
    }
}

impl ArcadeDriver for BbustersBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.state.rom_set
    }

    fn hardware_summary(&self) -> String {
        format!(
            "SNK Beast Busters ({}): M68000 @ 12 MHz, Z80 @ 4 MHz, YM2610 @ 8 MHz, uPD7004 3x Lightgun, 256x224 @ 60 Hz",
            self.state.rom_set.shortname
        )
    }

    fn reset(&mut self) {
        self.state.reset();
        {
            let mut bus = BbustersM68kBus(&mut self.state);
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.mixer.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.render_audio = render_audio;
        self.state.update_gun_cursors();
        self.state.ym_stereo_buf.clear();

        let speed_pct = u64::from(self.state.config.cpu_speed_percent.clamp(50, 400));
        let frame_m68k = (M68K_CYCLES_PER_FRAME * speed_pct) / 100;
        let slices = (frame_m68k / M68K_CYCLES_PER_SLICE).max(1);

        let m68k_start = self.main_cpu.cycles();
        let z80_start = self.audio_cpu.cycles();
        let z80_frame_cycles = Z80_CLOCK_HZ / REFRESH_HZ; // 66_666

        for s in 0..slices {
            let m68k_target = m68k_start + ((s + 1) * frame_m68k) / slices;
            let z80_target = z80_start + ((s + 1) * z80_frame_cycles) / slices;

            {
                let mut bus = BbustersM68kBus(&mut self.state);
                self.main_cpu.run(&mut bus, m68k_target);
            }
            {
                let mut bus = BbustersZ80Bus(&mut self.state);
                self.audio_cpu.run(&mut bus, z80_target);
            }
            self.state.catch_up_ym2610(self.audio_cpu.cycles());
        }

        // VBlank rising edge: double-buffer both sprite banks and assert 68000 IPL 6.
        self.state.spriteram_buf[0].copy_from_slice(&self.state.spriteram[0]);
        self.state.spriteram_buf[1].copy_from_slice(&self.state.spriteram[1]);
        self.state.irq6_pending = true;
        self.main_cpu.invalidate_irq_cache();

        if render_video {
            self.render_frame();
        }
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.mixer.mix_resampled_stereo(&self.state.ym_stereo_buf, 256);
            let _ = self.mixer.finish_frame(false);
        }

        self.state.frame_count += 1;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        90
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = data.len().min(self.state.eeprom.len());
        self.state.eeprom[..len].copy_from_slice(&data[..len]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BBST", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.state.work_ram.state(io);
            self.state.tx_vram.state(io);
            self.state.spriteram[0].state(io);
            self.state.spriteram[1].state(io);
            self.state.spriteram_buf[0].state(io);
            self.state.spriteram_buf[1].state(io);
            self.state.spr_extra_ram[0].state(io);
            self.state.spr_extra_ram[1].state(io);
            self.state.pf_vram[0].state(io);
            self.state.pf_vram[1].state(io);
            self.state.pf_extra_ram.state(io);
            self.state.pf_scroll.state(io);
            self.state.palette_ram.state(io);
            self.state.eeprom.state(io);
            self.state.gun_recoil.state(io);
            self.state.coin_counters.state(io);
            self.state.irq6_pending.state(io);
            self.state.adc.state(io);
            self.state.gun_norm_x.state(io);
            self.state.gun_norm_y.state(io);
            self.state.adc_channels.state(io);
            self.state.z80_ram.state(io);
            self.state.soundlatch_main_to_snd.state(io);
            self.state.soundlatch_snd_to_main.state(io);
            self.state.z80_nmi_pending.state(io);
            self.state.ym2610.state(io);
            self.state.last_z80_audio_cycle.state(io);
            self.state.ym_cycle_rem.state(io);
            self.state.frame_count.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }
}

/// Constructs a Beast Busters board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BbustersBoard::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::namco_snk::snk_mod::bbusters_roms;

    #[test]
    fn rom_manifest_contains_parent_and_all_four_clones() {
        assert_eq!(bbusters_roms::ROM_SETS.len(), 5);
        assert_eq!(bbusters_roms::ROM_SETS[0].shortname, "bbusters");
        assert!(bbusters_roms::ROM_SETS[0].parent.is_none());
        let clones: Vec<&str> = bbusters_roms::ROM_SETS[1..].iter().map(|s| s.shortname).collect();
        assert_eq!(clones, vec!["bbustersu", "bbustersua", "bbustersj", "bbustersja"]);
        for desc in bbusters_roms::ROM_SETS {
            assert_eq!(desc.driver_id, DRIVER_ID);
            assert!(desc.uses_pointer);
            assert!(desc.uses_analog);
        }
    }

    #[test]
    fn upd7004_adc_latches_channel_and_asserts_eoc_flipflop_until_read() {
        let mut adc = Upd7004::new();
        let channels = [0x1A6, 0x23A, 0x1F6, 0x1DE, 0x21E, 0x212];
        adc.write(1, 0x00, 0, &channels); // div = 1
        adc.write(0, 0x01, 100, &channels); // select GUNX1 (0x23A)
        assert!(!adc.eoc_ff);

        adc.update(103, &channels);
        assert_eq!(adc.sar, 0x23A);
        assert!(!adc.eoc_ff);

        adc.update(403, &channels);
        assert!(adc.eoc_ff);

        let hi = adc.read(1, 405, &channels);
        assert!(!adc.eoc_ff);
        let lo = adc.read(0, 410, &channels);
        let combined = (u16::from(hi) << 2) | (u16::from(lo) >> 6);
        assert_eq!(combined, 0x23A);
    }

    #[test]
    fn gun_adc_curve_maps_edges_and_center_accurately() {
        assert_eq!(map_gun_adc(0.0, GUN_ADC_BOUNDS[1]), 0x136);
        assert_eq!(map_gun_adc(0.5, GUN_ADC_BOUNDS[1]), 0x23A);
        assert_eq!(map_gun_adc(1.0, GUN_ADC_BOUNDS[1]), 0x36A);
    }

    #[test]
    fn sprite_tile_decoder_unpacks_first_nibble_quadrant() {
        let mut rom = vec![0u8; 128];
        // Pixel (0, 0): plane 0 = bit 7 of byte 0, plane 1 = bit 3 of byte 0,
        // plane 2 = bit 7 of byte 1, plane 3 = bit 3 of byte 1 => pen 0b1011 (11).
        rom[0] = 0b1000_0000;
        rom[1] = 0b1000_1000;
        let decoded = decode_sprite_tiles(&rom);
        assert_eq!(decoded[0], 0b1011);
    }

    #[test]
    fn upd7004_state_roundtrip_preserves_conversion_and_eoc_latch() {
        let mut adc = Upd7004::new();
        let channels = [0x123, 0x246, 0x155, 0x2AA, 0x188, 0x299];
        adc.write(1, 0x01, 10, &channels); // div = 2
        adc.write(0, 0x03, 20, &channels); // ch 3 = 0x2AA
        adc.update(30, &channels);

        let mut save_io = StateIo::save();
        adc.state(&mut save_io);
        let blob = save_io.into_bytes();

        let mut restored = Upd7004::new();
        let mut load_io = StateIo::load(blob);
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        assert_eq!(restored.sar, 0x2AA);
        assert_eq!(restored.div, 2);
        assert_eq!(restored.phase, 2);

        restored.update(700, &channels);
        assert!(restored.eoc_ff);
    }
}
