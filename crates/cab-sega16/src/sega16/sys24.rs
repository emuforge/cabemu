//! Sega System 24 board driver.
//!
//! Hardware:
//! - Dual Motorola 68000 CPUs at 10 MHz (20 MHz master / 2); optional Hitachi FD1094
//!   encryption on the sub-CPU (`subcpu:key`).
//! - 256 KiB main BIOS ROM, 256 KiB sub-CPU work RAM, 256 KiB shared work RAM.
//! - Optional floppy disk controller (MB89311 / custom Sega 837-6443) and/or banked
//!   4 MiB ROM daughterboard (`315-5295` / `EPM5032DC` magic latch protection).
//! - Sega `315-5296` 8-port I/O controller, optional `834-6510` I/O board with NEC
//!   uPD4701A rotary encoders and OKI MSM6253 A/D converters.
//! - Sega `segaic24` medium-resolution (`496x384` at `57.52416 Hz`) all-RAM video:
//!   `315-5292` tilemap generator (4 layers in 2 pairs, 128 KiB 4bpp char RAM, 64 KiB
//!   tile/scroll/window RAM), `315-5293` linked-list tile-based sprite generator
//!   (256 KiB sprite RAM), `315-5294` priority mixer, and `315-5242` 15-bit palette
//!   (8192 entries with shadow/highlight).
//! - Yamaha YM2151 (OPM) at 4 MHz and 8-bit R2R DAC via `315-5296` Port H.
//!
//! Derived from audited MAME `mame0289` (`src/mame/sega/segas24.cpp`,
//! `src/mame/sega/segaic24.cpp`, `src/mame/sega/segaic24.h`,
//! `src/mame/sega/315_5296.cpp`, `src/devices/machine/upd4701.cpp`,
//! `src/devices/machine/msm6253.cpp`, BSD-3-Clause).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;

use crate::drive::{Drive, Shifter};
use crate::sega16::crypt315::Io315_5296;
use crate::sega16::fd1094::Fd1094;
use crate::sega16::manifests_scaler::{find_game_meta, find_rom_layout};
use crate::sega16::rom_layout::unpack_set_roms;
use crate::{
    ArcadeDriver, ArcadePad, ControlHint, Difficulty, DriverConfig, FrameInput, VideoFrame,
};

/// Native horizontal resolution in pixels.
const SCREEN_W: usize = 496;
/// Native vertical resolution in pixels.
const SCREEN_H: usize = 384;
/// Total scanlines per frame (including vertical blanking).
const TOTAL_SCANLINES: usize = 424;

/// Dual 68000 clock frequency in Hz (`20 MHz / 2`).
const CPU_CLOCK_HZ: u64 = 10_000_000;
/// Exact 68000 cycles per scanline (`10 MHz * 656 / 16 MHz = 410`).
const CYCLES_PER_LINE: u64 = 410;
/// Exact 68000 cycles per video frame (`410 * 424 = 173,840`).
const CYCLES_PER_FRAME: u64 = CYCLES_PER_LINE * (TOTAL_SCANLINES as u64);
/// Exact 68000 cycles per YM2151 native stereo sample (`10 MHz / (4 MHz / 64) = 160`).
const YM_CYCLES_PER_SAMPLE: u64 = 160;
/// Exact 68000 cycles per FRC mode 0 tick (`10 MHz / 24`).
const FRC_DIV_MODE0: u64 = 24;
/// Exact 68000 cycles per FRC mode 1 tick and periodic FRC IRQ (`10 MHz / 1536`).
const FRC_DIV_MODE1: u64 = 1536;
/// Gain Ground temporary sub-CPU slowdown duration (2 seconds at 10 MHz).
const GGROUND_SLOW_CYCLES: u64 = 20_000_000;
/// Maximum CPU cycles per synchronized dual-CPU interleaving quantum.
const MAX_QUANTUM_CYCLES: u64 = 205;
/// Floppy drive spindle index pulse period in frames.
/// A real 3.5" 300 RPM drive rotates every ~11.5 frames at 57.52 Hz; with a full-frame
/// index pulse window, 16 frames (~278 ms) is the fastest cadence that safely clears the
/// System 24 BIOS index-rate check at 0x852 across Bonanza Bros, Gain Ground, and Crack Down.
const FDC_INDEX_FRAMES: u8 = 16;

/// Main BIOS ROM window size (256 KiB).
const MAIN_ROM_SIZE: usize = 0x40000;
/// Sub-CPU and shared work RAM size (256 KiB each).
const WORK_RAM_SIZE: usize = 0x40000;
/// ROM daughterboard size (4 MiB = 16 x 256 KiB banks).
const ROMBOARD_SIZE: usize = 0x40_0000;
/// Tilemap RAM size in 16-bit words (64 KiB = 32,768 words).
const TILE_RAM_WORDS: usize = 0x8000;
/// Character RAM size in 16-bit words (128 KiB = 65,536 words = 4096 tiles).
const CHAR_RAM_WORDS: usize = 0x10000;
/// Sprite RAM size in 16-bit words (256 KiB = 131,072 words).
const SPRITE_RAM_WORDS: usize = 0x20000;
/// Palette RAM size in 16-bit words (16 KiB = 8192 entries).
const PALETTE_ENTRIES: usize = 0x2000;

/// Interrupt mask bit indices (68000 IPL is `bit + 1`).
const IRQ_YM2151: u8 = 1;
const IRQ_TIMER: u8 = 2;
const IRQ_VBLANK: u8 = 3;
const IRQ_SPRITE: u8 = 4;
const IRQ_FRC: u8 = 5;

/// Protection magic latch bit-permutation tables (from MAME `segas24.cpp`).
const MLT_MAHMAJN: [u8; 8] = [5, 1, 6, 2, 3, 7, 4, 0];
const MLT_MAHMAJN2: [u8; 8] = [6, 0, 5, 3, 1, 4, 2, 7];
const MLT_QGH: [u8; 8] = [3, 7, 4, 0, 2, 6, 5, 1];
const MLT_BNZABROS: [u8; 8] = [2, 4, 0, 5, 7, 3, 1, 6];
const MLT_QROUKA: [u8; 8] = [1, 6, 4, 7, 0, 5, 3, 2];
const MLT_QUIZMEKU: [u8; 8] = [0, 3, 2, 4, 6, 1, 7, 5];
const MLT_DCCLUB: [u8; 8] = [4, 7, 3, 0, 2, 6, 5, 1];

/// Input port wiring variant across System 24 games.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum IoVariant {
    Generic,
    GainGround,
    Hotrod,
    Golf,
    Quiz4P,
    Mahjong,
}

/// Static per-game hardware profile derived from `manifests_scaler` metadata.
#[derive(Clone, Copy, Debug)]
struct S24Profile {
    io_variant: IoVariant,
    mlatch_table: Option<&'static [u8; 8]>,
    track_size: usize,
    has_romboard: bool,
    upd4701_count: u8,
    has_adc: bool,
    is_gground: bool,
    default_dsw: u8,
    /// Difficulty bit mask and values `[Easiest, Easy, Normal, Hard, Hardest]` if supported.
    diff_bits: Option<(u8, [u8; 5])>,
}

fn select_profile(
    shortname: &str,
    has_floppy_region: bool,
    has_romboard_region: bool,
) -> S24Profile {
    let meta = find_game_meta(shortname);
    let init = meta.map_or("", |m| m.init);
    let machine = meta.map_or("", |m| m.machine);
    let input = meta.map_or("", |m| m.input);

    let mlatch_table = match init {
        "init_mahmajn" => Some(&MLT_MAHMAJN),
        "init_mahmajn2" => Some(&MLT_MAHMAJN2),
        "init_qgh" => Some(&MLT_QGH),
        "init_bnzabros" => Some(&MLT_BNZABROS),
        "init_qrouka" => Some(&MLT_QROUKA),
        "init_quizmeku" => Some(&MLT_QUIZMEKU),
        "init_dcclub" | "init_dcclubfd" => Some(&MLT_DCCLUB),
        _ => None,
    };

    let track_size = match init {
        "init_hotrod" | "init_sspiritj" => 0x2F00,
        "init_bnzabros" | "init_sspirits" | "init_dcclubfd" | "init_sgmast" | "init_qsww"
        | "init_gground" | "init_crkdown" | "init_roughrac" => 0x2D00,
        "init_qgh" | "init_dcclub" | "init_qrouka" | "init_quizmeku" | "init_mahmajn"
        | "init_mahmajn2" => 0,
        _ => {
            if has_floppy_region {
                0x2D00
            } else {
                0
            }
        }
    };

    let has_romboard = has_romboard_region
        || matches!(
            machine,
            "system24_rom" | "system24_floppy_rom" | "dcclub" | "dcclubj" | "mahmajn"
        );

    let (upd4701_count, has_adc) = match machine {
        "system24_floppy_hotrod" => (2, true),
        "system24_floppy_fd_upd" | "sgmastj" | "dcclubj" => (1, false),
        _ => (0, false),
    };

    let io_variant = match input {
        "hotrod" | "hotrodj" => IoVariant::Hotrod,
        "gground" => IoVariant::GainGround,
        "sgmast" | "sgmastj" | "dcclub" | "dcclubj" => IoVariant::Golf,
        "quizmeku" | "qrouka" => IoVariant::Quiz4P,
        "mahmajn" => IoVariant::Mahjong,
        _ => IoVariant::Generic,
    };

    let (default_dsw, diff_bits) = match input {
        "bnzabros" => (0xFE, Some((0x30, [0x20, 0x20, 0x30, 0x10, 0x00]))),
        "roughrac" => (0xFD, Some((0x30, [0x20, 0x20, 0x30, 0x10, 0x00]))),
        "sspirits" => (0xFD, Some((0xC0, [0x80, 0x80, 0xC0, 0x40, 0x00]))),
        "qsww" => (0xFD, Some((0xC0, [0x80, 0x80, 0xC0, 0x40, 0x00]))),
        "qgh" => (0xFD, Some((0x0C, [0x08, 0x08, 0x0C, 0x04, 0x00]))),
        "sgmast" | "sgmastj" => (0xFD, Some((0xE0, [0x80, 0xC0, 0xE0, 0x40, 0x00]))),
        "dcclub" | "dcclubj" => (0xFB, Some((0xC0, [0x80, 0x80, 0xC0, 0x40, 0x00]))),
        "quizmeku" => (0xF0, Some((0xC0, [0x80, 0x80, 0xC0, 0x40, 0x00]))),
        "qrouka" => (0xFC, Some((0xC0, [0x80, 0x80, 0xC0, 0x40, 0x00]))),
        "mahmajn" => (0xFE, Some((0x30, [0x20, 0x20, 0x30, 0x10, 0x00]))),
        "gground" => (0xFD, Some((0x1C, [0x00, 0x08, 0x1C, 0x14, 0x04]))),
        _ => (0xFF, None),
    };

    S24Profile {
        io_variant,
        mlatch_table,
        track_size,
        has_romboard,
        upd4701_count,
        has_adc,
        is_gground: init == "init_gground",
        default_dsw,
        diff_bits,
    }
}

/// Converts a 15-bit Sega `315-5242` palette word into normal and shadow/highlight RGBA8888 entries.
#[inline]
fn decode_s24_palette_entry(data: u16) -> ([u8; 4], [u8; 4]) {
    let mut r = ((data & 0x000F) << 4) as i32;
    if (data & 0x1000) != 0 {
        r |= 8;
    }
    let mut g = (data & 0x00F0) as i32;
    if (data & 0x2000) != 0 {
        g |= 8;
    }
    let mut b = ((data & 0x0F00) >> 4) as i32;
    if (data & 0x4000) != 0 {
        b |= 8;
    }

    r |= r >> 5;
    g |= g >> 5;
    b |= b >> 5;

    let normal = [r as u8, g as u8, b as u8, 255];

    let (sr, sg, sb) = if (data & 0x8000) != 0 {
        // Highlight: 255 - 0.6 * (255 - c) = (255 * 4 + c * 6) / 10
        (255 - ((255 - r) * 6) / 10, 255 - ((255 - g) * 6) / 10, 255 - ((255 - b) * 6) / 10)
    } else {
        // Shadow: 0.6 * c
        ((r * 6) / 10, (g * 6) / 10, (b * 6) / 10)
    };
    let effect = [sr.clamp(0, 255) as u8, sg.clamp(0, 255) as u8, sb.clamp(0, 255) as u8, 255];
    (normal, effect)
}

/// NEC uPD4701A 2-axis 12-bit incremental encoder counter.
#[derive(Clone, Debug, Default)]
struct Upd4701 {
    x: u16,
    y: u16,
    start_x: u16,
    start_y: u16,
    latch_x: u16,
    latch_y: u16,
}

impl Upd4701 {
    fn reset(&mut self) {
        *self = Self::default();
    }

    fn add_xy(&mut self, dx: i16, dy: i16) {
        self.x = self.x.wrapping_add(dx as u16);
        self.y = self.y.wrapping_add(dy as u16);
    }

    fn read_xy(&mut self, offset: u32) -> u8 {
        self.latch_x = self.x.wrapping_sub(self.start_x) & 0x0FFF;
        self.latch_y = self.y.wrapping_sub(self.start_y) & 0x0FFF;
        let data = if (offset & 2) != 0 { self.latch_y } else { self.latch_x };
        if (offset & 1) != 0 { ((data >> 8) & 0x0F) as u8 } else { (data & 0xFF) as u8 }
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

/// OKI MSM6253 8-bit 4-channel serial A/D converter.
#[derive(Clone, Debug, Default)]
struct Msm6253 {
    shift_reg: u8,
    channels: [u8; 4],
}

impl Msm6253 {
    fn reset(&mut self) {
        self.shift_reg = 0;
        self.channels = [0x01; 4];
    }

    fn select_w(&mut self, data: u8) {
        self.shift_reg = self.channels[(data & 3) as usize];
    }

    fn d7_r(&mut self) -> u8 {
        let bit = self.shift_reg & 0x80;
        self.shift_reg <<= 1;
        bit | 0x7F
    }
}

impl Stateful for Msm6253 {
    fn state(&mut self, io: &mut StateIo) {
        self.shift_reg.state(io);
        self.channels.state(io);
    }
}

/// Complete shared System 24 board state accessed by both 68000 CPUs.
struct S24Board {
    profile: S24Profile,
    config: DriverConfig,

    // Read-only ROMs
    main_rom: Vec<u8>,
    romboard: Vec<u8>,
    floppy_orig: Vec<u8>,

    // Writable memory
    sub_ram: Vec<u8>,
    share_ram: Vec<u8>,
    floppy_ram: Vec<u8>,
    floppy_extra_written: bool,

    // Video hardware (315-5292 tile, 315-5293 sprite, 315-5294 mixer, 315-5242 palette)
    tile_ram: Vec<u16>,
    char_ram: Vec<u16>,
    sprite_ram: Vec<u16>,
    palette_ram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    mixer_regs: [u16; 16],

    // Preallocated rendering scratch buffers
    fb_idx: Vec<u16>,
    pri_buf: Vec<u8>,
    rgba_buf: Vec<u8>,
    spr_stack: Vec<(usize, Option<usize>)>,

    // Optional FD1094 on sub-CPU
    sub_fd1094: Option<Fd1094>,

    // I/O & Sound
    io_5296: Io315_5296,
    ym2151: Ym2151,
    ym_reset_n: bool,
    dac_val: u8,
    dac_active: bool,
    dac_prev_in: i32,
    dac_prev_out: i32,
    ym_buf: Vec<i16>,
    dac_buf: Vec<i16>,

    // Floppy controller state
    fdc_track_side: u8,
    fdc_mode: u8,
    fdc_status: u16,
    fdc_track: u16,
    fdc_sector: u16,
    fdc_data: u16,
    fdc_phys_track: u16,
    fdc_irq: bool,
    fdc_drq: bool,
    fdc_span: usize,
    fdc_pos: usize,
    fdc_index_count: u8,

    // ROM bank, FRC, and magic latch
    curbank: u8,
    mlatch: u8,
    frc_mode: u8,
    frc_base_cycle: u64,
    next_frc_cycle: u64,
    irq_frc_line: [bool; 2],

    // Programmable 12-bit timer & interrupt controller
    irq_tdata: u16,
    irq_tval: u16,
    irq_tmode: u8,
    irq_allow: [u8; 2],
    irq_timer_pend: [bool; 2],
    irq_yms: bool,
    irq_vblank: bool,
    irq_sprite: bool,
    irq_synctime: u64,
    irq_vsynctime: u64,
    next_timer_fire_cycle: u64,

    // Sub-CPU reset control & timing
    cnt1: bool,
    sub_halted: bool,
    pending_sub_reset: bool,
    irq_dirty: bool,
    partial_render_needed: bool,
    board_cycle: u64,
    ym_next_cycle: u64,
    audio_frac_accum: u64,
    gground_slow_until: u64,
    gground_sub_rem: u64,

    // Input snapshot & special controllers
    input: FrameInput,
    cur_input_line: u8,
    upd: [Upd4701; 2],
    adc: [Msm6253; 2],
    paddle_pos: u8,

    // Per-frame render flags
    render_audio: bool,
}

impl S24Board {
    fn new(
        profile: S24Profile,
        config: DriverConfig,
        mut main_rom: Vec<u8>,
        mut romboard: Vec<u8>,
        floppy_orig: Vec<u8>,
        sub_key: Option<&[u8]>,
    ) -> Self {
        if main_rom.len() < MAIN_ROM_SIZE {
            main_rom.resize(MAIN_ROM_SIZE, 0);
        }
        if profile.has_romboard && romboard.len() < ROMBOARD_SIZE {
            romboard.resize(ROMBOARD_SIZE, 0);
        }
        let floppy_ram = floppy_orig.clone();
        let sub_fd1094 = sub_key.map(Fd1094::new);

        let mut board = Self {
            profile,
            config,
            main_rom,
            romboard,
            floppy_orig,
            sub_ram: vec![0; WORK_RAM_SIZE],
            share_ram: vec![0; WORK_RAM_SIZE],
            floppy_ram,
            floppy_extra_written: false,
            tile_ram: vec![0; TILE_RAM_WORDS],
            char_ram: vec![0; CHAR_RAM_WORDS],
            sprite_ram: vec![0; SPRITE_RAM_WORDS],
            palette_ram: vec![0; PALETTE_ENTRIES],
            palette_rgba: vec![[0, 0, 0, 255]; PALETTE_ENTRIES * 2],
            mixer_regs: [0; 16],
            fb_idx: vec![0; SCREEN_W * SCREEN_H],
            pri_buf: vec![0; SCREEN_W * SCREEN_H],
            rgba_buf: vec![0; SCREEN_W * SCREEN_H * 4],
            spr_stack: Vec::with_capacity(512),
            sub_fd1094,
            io_5296: Io315_5296::new(),
            ym2151: Ym2151::new(),
            ym_reset_n: false,
            dac_val: 0,
            dac_active: false,
            dac_prev_in: 0,
            dac_prev_out: 0,
            ym_buf: Vec::with_capacity(2400),
            dac_buf: Vec::with_capacity(1200),
            fdc_track_side: 0,
            fdc_mode: 0,
            fdc_status: 0,
            fdc_track: 0,
            fdc_sector: 0,
            fdc_data: 0,
            fdc_phys_track: 0,
            fdc_irq: false,
            fdc_drq: false,
            fdc_span: 0,
            fdc_pos: 0,
            fdc_index_count: 0,
            curbank: 0,
            mlatch: 0,
            frc_mode: 0,
            frc_base_cycle: 0,
            next_frc_cycle: FRC_DIV_MODE1,
            irq_frc_line: [false; 2],
            irq_tdata: 0,
            irq_tval: 0,
            irq_tmode: 0,
            irq_allow: [0; 2],
            irq_timer_pend: [false; 2],
            irq_yms: false,
            irq_vblank: false,
            irq_sprite: false,
            irq_synctime: 0,
            irq_vsynctime: 0,
            next_timer_fire_cycle: u64::MAX,
            cnt1: false,
            sub_halted: true,
            pending_sub_reset: false,
            irq_dirty: false,
            partial_render_needed: false,
            board_cycle: 0,
            ym_next_cycle: YM_CYCLES_PER_SAMPLE,
            audio_frac_accum: 0,
            gground_slow_until: 0,
            gground_sub_rem: 0,
            input: FrameInput::default(),
            cur_input_line: 0,
            upd: [Upd4701::default(), Upd4701::default()],
            adc: [Msm6253::default(), Msm6253::default()],
            paddle_pos: 0,
            render_audio: false,
        };
        board.reset_hw();
        board
    }

    fn reset_hw(&mut self) {
        self.sub_ram.fill(0);
        self.share_ram.fill(0);
        self.tile_ram.fill(0);
        self.char_ram.fill(0);
        self.sprite_ram.fill(0);
        self.palette_ram.fill(0);
        self.rebuild_palette();
        self.mixer_regs = [0; 16];
        self.fb_idx.fill(0);
        self.pri_buf.fill(0);
        self.rgba_buf.fill(0);

        if let Some(fd) = &mut self.sub_fd1094 {
            fd.reset();
        }
        self.io_5296.reset();
        self.ym2151.reset();
        self.ym_reset_n = false;
        self.dac_val = 0;
        self.dac_active = false;
        self.dac_prev_in = 0;
        self.dac_prev_out = 0;
        self.ym_buf.clear();
        self.dac_buf.clear();

        self.fdc_track_side = 0;
        self.fdc_mode = 0;
        self.fdc_status = 0;
        self.fdc_track = 0;
        self.fdc_sector = 0;
        self.fdc_data = 0;
        self.fdc_phys_track = 0;
        self.fdc_irq = false;
        self.fdc_drq = false;
        self.fdc_span = 0;
        self.fdc_pos = 0;
        self.fdc_index_count = 0;

        self.curbank = 0;
        self.mlatch = 0;
        self.frc_mode = 0;
        self.frc_base_cycle = 0;
        self.next_frc_cycle = FRC_DIV_MODE1;
        self.irq_frc_line = [false; 2];

        self.irq_tdata = 0;
        self.irq_tval = 0;
        self.irq_tmode = 0;
        self.irq_allow = [0; 2];
        self.irq_timer_pend = [false; 2];
        self.irq_yms = false;
        self.irq_vblank = false;
        self.irq_sprite = false;
        self.irq_synctime = 0;
        self.irq_vsynctime = 0;
        self.next_timer_fire_cycle = u64::MAX;

        self.cnt1 = false;
        self.sub_halted = true;
        self.pending_sub_reset = false;
        self.irq_dirty = true;
        self.partial_render_needed = false;
        self.board_cycle = 0;
        self.ym_next_cycle = YM_CYCLES_PER_SAMPLE;
        self.audio_frac_accum = 0;
        self.gground_slow_until = 0;
        self.gground_sub_rem = 0;

        self.cur_input_line = 0;
        self.upd[0].reset();
        self.upd[1].reset();
        self.adc[0].reset();
        self.adc[1].reset();
        // The second MSM6253 has no inputs wired (`segas24.cpp`), so it reads 0xFF.
        self.adc[1].channels = [0xFF; 4];
        self.paddle_pos = 0;
    }

    fn rebuild_palette(&mut self) {
        for (i, &w) in self.palette_ram.iter().enumerate() {
            let (norm, eff) = decode_s24_palette_entry(w);
            self.palette_rgba[i] = norm;
            self.palette_rgba[i + PALETTE_ENTRIES] = eff;
        }
    }

    #[inline]
    fn write_palette_word(&mut self, idx: usize, data: u16, mask: u16) {
        let i = idx & (PALETTE_ENTRIES - 1);
        let val = (self.palette_ram[i] & !mask) | (data & mask);
        self.palette_ram[i] = val;
        let (norm, eff) = decode_s24_palette_entry(val);
        self.palette_rgba[i] = norm;
        self.palette_rgba[i + PALETTE_ENTRIES] = eff;
    }

    #[inline]
    fn effective_ipl(&self, is_sub: bool) -> u8 {
        let c = usize::from(is_sub);
        let allow = self.irq_allow[c];
        if self.irq_frc_line[c] {
            IRQ_FRC + 1
        } else if self.irq_sprite && (allow & (1 << IRQ_SPRITE)) != 0 {
            IRQ_SPRITE + 1
        } else if self.irq_vblank && (allow & (1 << IRQ_VBLANK)) != 0 {
            IRQ_VBLANK + 1
        } else if self.irq_timer_pend[c] && (allow & (1 << IRQ_TIMER)) != 0 {
            IRQ_TIMER + 1
        } else if self.irq_yms && (allow & (1 << IRQ_YM2151)) != 0 {
            IRQ_YM2151 + 1
        } else {
            0
        }
    }

    #[inline]
    fn next_event_cycle(&self) -> u64 {
        self.next_timer_fire_cycle.min(self.next_frc_cycle).min(self.ym_next_cycle)
    }

    fn catch_up_ym(&mut self, target: u64) {
        while self.ym_next_cycle <= target {
            self.ym_next_cycle += YM_CYCLES_PER_SAMPLE;
            if self.ym_reset_n {
                if self.render_audio {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym_buf.push(l);
                    self.ym_buf.push(r);
                } else {
                    self.ym2151.step_timers_only(1);
                }
                let ym_irq = self.ym2151.irq();
                if ym_irq != self.irq_yms {
                    self.irq_yms = ym_irq;
                    self.irq_dirty = true;
                }
            } else {
                if self.render_audio {
                    self.ym_buf.push(0);
                    self.ym_buf.push(0);
                }
                if self.irq_yms {
                    self.irq_yms = false;
                    self.irq_dirty = true;
                }
            }
            if self.render_audio {
                let x = if self.dac_active { (i32::from(self.dac_val) - 128) << 7 } else { 0 };
                let y = x - self.dac_prev_in + (self.dac_prev_out * 255) / 256;
                self.dac_prev_in = x;
                self.dac_prev_out = y.clamp(-16384, 16383);
                self.dac_buf.push(self.dac_prev_out as i16);
            }
        }
    }

    fn catch_up_frc(&mut self, target: u64) {
        while self.next_frc_cycle <= target {
            self.next_frc_cycle += FRC_DIV_MODE1;
            if self.frc_mode == 1 {
                if (self.irq_allow[0] & (1 << IRQ_FRC)) != 0 && !self.irq_frc_line[0] {
                    self.irq_frc_line[0] = true;
                    self.irq_dirty = true;
                }
                if (self.irq_allow[1] & (1 << IRQ_FRC)) != 0 && !self.irq_frc_line[1] {
                    self.irq_frc_line[1] = true;
                    self.irq_dirty = true;
                }
            }
        }
    }

    fn irq_timer_sync(&mut self, now: u64) {
        let now = now.max(self.irq_synctime);
        match self.irq_tmode {
            0 => {}
            1 => {
                let ppos = self.irq_synctime.saturating_sub(self.irq_vsynctime) / CYCLES_PER_LINE;
                let cpos = now.saturating_sub(self.irq_vsynctime) / CYCLES_PER_LINE;
                let delta = cpos.saturating_sub(ppos);
                self.irq_tval = self.irq_tval.saturating_add(delta.min(0xFFFF) as u16);
            }
            3 => {
                let ppos = (self.irq_synctime.saturating_sub(self.irq_vsynctime) * 4) / 5;
                let cpos = (now.saturating_sub(self.irq_vsynctime) * 4) / 5;
                let delta = cpos.saturating_sub(ppos);
                self.irq_tval = self.irq_tval.saturating_add(delta.min(0xFFFF) as u16);
            }
            _ => {}
        }
        self.irq_synctime = now;
    }

    fn check_timer_overflow(&mut self) {
        if self.irq_tval >= 0x1000 {
            let reload = self.irq_tdata & 0x0FFF;
            let period = 0x1000u32.saturating_sub(u32::from(reload)).max(1);
            let excess = u32::from(self.irq_tval - 0x1000);
            self.irq_tval = reload + ((excess % period) as u16);
            self.irq_timer_pend = [true, true];
            self.irq_dirty = true;
            if self.irq_tmode == 1 {
                self.partial_render_needed = true;
            }
        }
    }

    fn schedule_next_timer(&mut self, now: u64) {
        let rem = 0x1000u64.saturating_sub(u64::from(self.irq_tval & 0x0FFF)).max(1);
        self.next_timer_fire_cycle = match self.irq_tmode {
            1 => {
                let cpos = now.saturating_sub(self.irq_vsynctime) / CYCLES_PER_LINE;
                self.irq_vsynctime + (cpos + rem) * CYCLES_PER_LINE
            }
            3 => {
                let cpos = (now.saturating_sub(self.irq_vsynctime) * 4) / 5;
                let target = cpos + rem;
                self.irq_vsynctime + (target * 5).div_ceil(4)
            }
            _ => u64::MAX,
        };
    }

    fn catch_up_timer(&mut self, target: u64) {
        if target >= self.next_timer_fire_cycle {
            self.irq_timer_sync(target);
            self.check_timer_overflow();
            self.schedule_next_timer(target);
        }
    }

    fn catch_up_peripherals(&mut self, target: u64) {
        self.catch_up_ym(target);
        self.catch_up_frc(target);
        self.catch_up_timer(target);
    }

    // -----------------------------------------------------------------------
    // 12-bit IRQ timer register access (0xA00000..=0xAFFFFF)
    // -----------------------------------------------------------------------

    fn irq_r(&mut self, word_offset: u32, at: u64) -> u16 {
        match word_offset & 3 {
            2 => {
                self.irq_timer_pend[0] = false;
                self.irq_dirty = true;
            }
            3 => {
                self.irq_timer_pend[1] = false;
                self.irq_dirty = true;
            }
            _ => {}
        }
        self.irq_timer_sync(at);
        self.check_timer_overflow();
        self.schedule_next_timer(at);
        self.irq_tval & 0x0FFF
    }

    fn irq_w(&mut self, word_offset: u32, data: u16, mask: u16, at: u64) {
        match word_offset & 3 {
            0 => {
                self.irq_timer_sync(at);
                self.check_timer_overflow();
                self.irq_tdata = ((self.irq_tdata & !mask) | (data & mask)) & 0x0FFF;
                self.schedule_next_timer(at);
            }
            1 => {
                if (mask & 0x00FF) != 0 {
                    let old_tmode = self.irq_tmode;
                    self.irq_timer_sync(at);
                    self.check_timer_overflow();
                    self.irq_tmode = (data & 3) as u8;
                    if self.irq_tmode == 0 && old_tmode != 0 {
                        self.irq_tval = self.irq_tval.wrapping_add(1);
                        self.check_timer_overflow();
                    }
                    self.schedule_next_timer(at);
                }
            }
            2 => {
                self.irq_allow[0] = (data & 0x3F) as u8;
                self.irq_timer_pend[0] = false;
                self.irq_dirty = true;
            }
            _ => {
                self.irq_allow[1] = (data & 0x3F) as u8;
                self.irq_timer_pend[1] = false;
                self.irq_dirty = true;
            }
        }
    }

    // -----------------------------------------------------------------------
    // Floppy Disk Controller (0xB00000..=0xB7FFFF)
    // -----------------------------------------------------------------------

    fn fdc_r(&mut self, word_offset: u32) -> u16 {
        if self.profile.track_size == 0 || self.floppy_ram.is_empty() {
            return 0xFFFF;
        }
        match word_offset & 3 {
            0 => {
                self.fdc_irq = false;
                self.fdc_status
            }
            1 => self.fdc_track,
            2 => self.fdc_sector,
            _ => {
                let res = self.fdc_data;
                if self.fdc_drq {
                    self.fdc_span = self.fdc_span.saturating_sub(1);
                    if self.fdc_span > 0 {
                        self.fdc_pos = self.fdc_pos.saturating_add(1);
                        self.fdc_data =
                            u16::from(self.floppy_ram.get(self.fdc_pos).copied().unwrap_or(0));
                    } else {
                        self.fdc_drq = false;
                        self.fdc_status = 0;
                        self.fdc_irq = true;
                    }
                }
                res
            }
        }
    }

    fn fdc_w(&mut self, word_offset: u32, data: u16, mask: u16) {
        if self.profile.track_size == 0 || self.floppy_ram.is_empty() {
            return;
        }
        if (mask & 0x00FF) == 0 {
            return;
        }
        let val = data & 0x00FF;
        match word_offset & 3 {
            0 => {
                self.fdc_irq = false;
                match val >> 4 {
                    0x0 => {
                        self.fdc_phys_track = 0;
                        self.fdc_track = 0;
                        self.fdc_irq = true;
                        self.fdc_status = 4;
                    }
                    0x1 => {
                        self.fdc_phys_track = self.fdc_data;
                        self.fdc_track = self.fdc_data;
                        self.fdc_irq = true;
                        self.fdc_status = if self.fdc_track != 0 { 0 } else { 4 };
                    }
                    0x9 => {
                        self.fdc_track_side = if (val & 8) != 0 { 1 } else { 0 };
                        self.fdc_mode = 0x9;
                        self.fdc_pos = self.profile.track_size
                            * (2 * usize::from(self.fdc_phys_track)
                                + usize::from(self.fdc_track_side));
                        self.fdc_span = self.profile.track_size;
                        self.fdc_status = 3;
                        self.fdc_drq = true;
                        self.fdc_data =
                            u16::from(self.floppy_ram.get(self.fdc_pos).copied().unwrap_or(0));
                    }
                    0xB => {
                        self.fdc_track_side = if (val & 8) != 0 { 1 } else { 0 };
                        self.fdc_mode = 0xB;
                        self.fdc_pos = self.profile.track_size
                            * (2 * usize::from(self.fdc_phys_track)
                                + usize::from(self.fdc_track_side));
                        self.fdc_span = self.profile.track_size;
                        self.fdc_status = 3;
                        self.fdc_drq = true;
                    }
                    0xD => {
                        self.fdc_mode = 0xD;
                        self.fdc_span = 0;
                        self.fdc_drq = false;
                        self.fdc_irq = (val & 1) != 0;
                        self.fdc_status = 0;
                    }
                    _ => {}
                }
            }
            1 => {
                self.fdc_track = val;
            }
            2 => {
                self.fdc_sector = val;
            }
            _ => {
                if self.fdc_drq {
                    if let Some(slot) = self.floppy_ram.get_mut(self.fdc_pos) {
                        *slot = val as u8;
                        if self.fdc_pos >= 2 * self.profile.track_size {
                            self.floppy_extra_written = true;
                        }
                    }
                    self.fdc_pos = self.fdc_pos.saturating_add(1);
                    self.fdc_span = self.fdc_span.saturating_sub(1);
                    if self.fdc_span == 0 {
                        self.fdc_drq = false;
                        self.fdc_status = 0;
                        self.fdc_irq = true;
                    }
                }
                self.fdc_data = val;
            }
        }
    }

    fn fdc_status_r(&self) -> u16 {
        if self.profile.track_size == 0 || self.floppy_ram.is_empty() {
            return 0xFFFF;
        }
        0x90 | if self.fdc_irq { 2 } else { 0 }
            | if self.fdc_drq { 1 } else { 0 }
            | if self.fdc_phys_track != 0 { 0x40 } else { 0 }
            | if self.fdc_index_count != 0 { 0x20 } else { 0 }
    }

    // -----------------------------------------------------------------------
    // FRC & Protection Magic Latch (0xBC0001..0xBC0007, 0xCC0001..0xCC0007)
    // -----------------------------------------------------------------------

    fn frc_r(&self, at: u64) -> u8 {
        let elapsed = at.saturating_sub(self.frc_base_cycle);
        if self.frc_mode != 0 {
            ((elapsed / FRC_DIV_MODE1) % 0x67) as u8
        } else {
            ((elapsed / FRC_DIV_MODE0) & 0xFF) as u8
        }
    }

    fn frc_w(&mut self) {
        if self.irq_frc_line[0] || self.irq_frc_line[1] {
            self.irq_frc_line = [false; 2];
            self.irq_dirty = true;
        }
    }

    fn frc_mode_w(&mut self, data: u8, at: u64) {
        self.frc_base_cycle = at;
        self.frc_mode = data & 1;
    }

    fn mlatch_w(&mut self, data: u8) {
        let Some(table) = self.profile.mlatch_table else {
            return;
        };
        if data == 0xFF {
            self.mlatch = 0x00;
        } else {
            let mut mxor = 0u8;
            for (i, &bit_dst) in table.iter().enumerate() {
                if (self.mlatch & (1 << i)) != 0 {
                    mxor |= 1 << bit_dst;
                }
            }
            self.mlatch = data ^ mxor;
        }
    }

    // -----------------------------------------------------------------------
    // Sega 315-5296 I/O Port Mapping
    // -----------------------------------------------------------------------

    fn encode_std_pad(pad: ArcadePad, service_bit: bool) -> u8 {
        let mut v = 0xFFu8;
        if pad.has(ArcadePad::BTN3) {
            v &= !0x01;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x02;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x04;
        }
        if service_bit {
            v &= !0x08;
        }
        if pad.has(ArcadePad::DOWN) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::UP) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::RIGHT) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::LEFT) {
            v &= !0x80;
        }
        v
    }

    fn read_service_port(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let p3 = self.input.pads[2];
        let p4 = self.input.pads[3];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x04;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x08;
        }
        if p1.has(ArcadePad::START) {
            v &= !0x10;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x20;
        }
        if p3.has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if p4.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn read_coinage_dsw(&self) -> u8 {
        if self.config.free_play {
            0x00
        } else if self.input.dip_a != 0 {
            self.input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        }
    }

    fn read_game_dsw(&self) -> u8 {
        if self.input.dip_b != 0 {
            return self.input.dip_b;
        }
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        let mut dsw = self.profile.default_dsw;
        if let Some((mask, vals)) = self.profile.diff_bits {
            let idx = match self.config.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest => Some(0),
                Difficulty::Easy => Some(1),
                Difficulty::Normal => Some(2),
                Difficulty::Hard => Some(3),
                Difficulty::Hardest => Some(4),
            };
            if let Some(i) = idx {
                dsw = (dsw & !mask) | (vals[i] & mask);
            }
        }
        dsw
    }

    fn read_io_port_in(&self, port: usize) -> u8 {
        match port {
            0 => match self.profile.io_variant {
                IoVariant::Generic | IoVariant::GainGround => Self::encode_std_pad(
                    self.input.pads[0],
                    self.input.pads[1].has(ArcadePad::SERVICE),
                ),
                IoVariant::Hotrod => {
                    let mut v = 0xFFu8;
                    for (i, pad) in self.input.pads.iter().enumerate() {
                        if pad.has(ArcadePad::COIN) {
                            v &= !(1 << i);
                        }
                    }
                    v
                }
                IoVariant::Golf => {
                    const POS: [u8; 16] = [0, 1, 3, 2, 6, 4, 12, 8, 9, 0, 0, 0, 0, 0, 0, 0];
                    let p1 = self.input.pads[0];
                    let mut low = 0x0Fu8;
                    if p1.has(ArcadePad::BTN3) || p1.has(ArcadePad::LEFT) {
                        low &= !0x01;
                    }
                    if p1.has(ArcadePad::BTN1) {
                        low &= !0x02;
                    }
                    if p1.has(ArcadePad::BTN4) || p1.has(ArcadePad::RIGHT) {
                        low &= !0x04;
                    }
                    if p1.has(ArcadePad::BTN2) {
                        low &= !0x08;
                    }
                    let hi = (!POS[usize::from(self.paddle_pos >> 4)] << 4) & 0xF0;
                    low | hi
                }
                IoVariant::Quiz4P => {
                    let p1 = self.input.pads[0];
                    let p3 = self.input.pads[2];
                    let mut v = Self::encode_std_pad(p1, false) | 0x0D;
                    if p3.has(ArcadePad::START) {
                        v &= !0x01;
                    }
                    if p3.has(ArcadePad::BTN1) {
                        v &= !0x08;
                    }
                    v
                }
                IoVariant::Mahjong => !(1u8 << (self.cur_input_line & 7)),
            },
            1 => match self.profile.io_variant {
                IoVariant::Generic | IoVariant::GainGround => Self::encode_std_pad(
                    self.input.pads[1],
                    self.input.pads[2].has(ArcadePad::SERVICE),
                ),
                IoVariant::Hotrod => {
                    let mut v = 0xFFu8;
                    for (i, pad) in self.input.pads.iter().enumerate() {
                        if pad.has(ArcadePad::SERVICE) {
                            v &= !(1 << (i + 3));
                        }
                    }
                    v
                }
                IoVariant::Golf | IoVariant::Mahjong => 0xFF,
                IoVariant::Quiz4P => {
                    let p2 = self.input.pads[1];
                    let p4 = self.input.pads[3];
                    let mut v = Self::encode_std_pad(p2, false) | 0x0D;
                    if p4.has(ArcadePad::START) {
                        v &= !0x01;
                    }
                    if p4.has(ArcadePad::BTN1) {
                        v &= !0x08;
                    }
                    v
                }
            },
            2 => match self.profile.io_variant {
                IoVariant::Generic | IoVariant::Hotrod => 0xFF,
                IoVariant::GainGround => {
                    let p3 = self.input.pads[2];
                    let mut v =
                        Self::encode_std_pad(p3, self.input.pads[3].has(ArcadePad::SERVICE));
                    v |= 0x01;
                    if p3.has(ArcadePad::COIN) {
                        v &= !0x01;
                    }
                    v
                }
                IoVariant::Golf => {
                    const POS: [u8; 16] = [0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 3, 2, 0, 0, 0, 0];
                    (!POS[usize::from(self.paddle_pos >> 4)] & 0x03) | 0xFC
                }
                IoVariant::Quiz4P => {
                    let p3 = self.input.pads[2];
                    let p4 = self.input.pads[3];
                    let mut v = 0xFFu8;
                    if p4.has(ArcadePad::DOWN) {
                        v &= !0x01;
                    }
                    if p4.has(ArcadePad::UP) {
                        v &= !0x02;
                    }
                    if p4.has(ArcadePad::RIGHT) {
                        v &= !0x04;
                    }
                    if p4.has(ArcadePad::LEFT) {
                        v &= !0x08;
                    }
                    if p3.has(ArcadePad::DOWN) {
                        v &= !0x10;
                    }
                    if p3.has(ArcadePad::UP) {
                        v &= !0x20;
                    }
                    if p3.has(ArcadePad::RIGHT) {
                        v &= !0x40;
                    }
                    if p3.has(ArcadePad::LEFT) {
                        v &= !0x80;
                    }
                    v
                }
                IoVariant::Mahjong => {
                    let p1 = self.input.pads[0];
                    let mut v = 0xFFu8;
                    match self.cur_input_line & 7 {
                        0 => {
                            if p1.has(ArcadePad::BTN1) {
                                v &= !0x01;
                            }
                            if p1.has(ArcadePad::BTN2) {
                                v &= !0x02;
                            }
                            if p1.has(ArcadePad::BTN3) {
                                v &= !0x04;
                            }
                            if p1.has(ArcadePad::BTN4) {
                                v &= !0x08;
                            }
                        }
                        4 => {
                            if p1.has(ArcadePad::START) {
                                v &= !0x01;
                            }
                        }
                        5 => {
                            if p1.has(ArcadePad::BTN5) {
                                v &= !0x02;
                            }
                            if p1.has(ArcadePad::BTN6) {
                                v &= !0x04;
                            }
                        }
                        _ => {}
                    }
                    v
                }
            },
            4 => self.read_service_port(),
            5 => self.read_coinage_dsw(),
            6 => self.read_game_dsw(),
            _ => 0xFF,
        }
    }

    fn write_io_5296(&mut self, offset: u32, data: u8, at: u64) {
        let reg = offset & 0x3F;
        let is_mahjong = self.profile.io_variant == IoVariant::Mahjong;
        let mut cur_input_line = self.cur_input_line;
        let mut dac_written: Option<u8> = None;

        self.io_5296.write(reg, data, |port, val| match port {
            3 if is_mahjong => {
                if (val & 4) != 0 {
                    cur_input_line = (cur_input_line + 1) & 7;
                }
            }
            7 => {
                dac_written = Some(val);
            }
            _ => {}
        });
        self.cur_input_line = cur_input_line;

        if reg == 7
            && let Some(val) = dac_written
        {
            self.catch_up_ym(at);
            self.dac_val = val;
            self.dac_active = true;
        }

        if reg == 0x0E {
            let new_cnt1 = (data & 0x02) != 0;
            if new_cnt1 != self.cnt1 {
                self.cnt1 = new_cnt1;
                if new_cnt1 {
                    self.sub_halted = false;
                    self.pending_sub_reset = true;
                    if self.profile.is_gground {
                        self.gground_slow_until = at.saturating_add(GGROUND_SLOW_CYCLES);
                        self.gground_sub_rem = 0;
                    }
                } else {
                    self.sub_halted = true;
                }
            }

            let new_ym_reset_n = (data & 0x04) != 0;
            if new_ym_reset_n != self.ym_reset_n {
                self.catch_up_ym(at);
                self.ym_reset_n = new_ym_reset_n;
                if new_ym_reset_n {
                    self.ym2151.reset();
                }
                let ym_irq = self.ym_reset_n && self.ym2151.irq();
                if ym_irq != self.irq_yms {
                    self.irq_yms = ym_irq;
                    self.irq_dirty = true;
                }
            }
        }
    }

    fn update_frame_inputs(&mut self, input: &FrameInput) {
        self.input = *input;

        // Update uPD4701A rotary steering/angle encoders.
        // Rough Racer, the wheel game without analog pedals, misses a turn in its shop that is faster
        // than 15 counts a frame.
        let slow = !self.profile.has_adc;
        let steer = |p: usize| {
            let x = input.drive.steer(input.axes[p][0]);
            if slow { (i32::from(x) * 15 / 32) as i16 } else { x }
        };
        if self.profile.upd4701_count >= 1 {
            let d0 = Self::dial_delta(input.pads[0], steer(0), input.pointer.dx);
            let d1 = Self::dial_delta(input.pads[1], steer(1), 0.0);
            self.upd[0].add_xy(d0, d1);
        }
        if self.profile.upd4701_count >= 2 {
            let d2 = Self::dial_delta(input.pads[2], steer(2), 0.0);
            let d3 = Self::dial_delta(input.pads[3], steer(3), 0.0);
            self.upd[1].add_xy(d2, d3);
        }

        // Hot Rod's gas pedals on the MSM6253 (0x01 released to 0xFF), on the driving layout.
        if self.profile.has_adc {
            for (p, pedal) in self.adc[0].channels.iter_mut().enumerate() {
                *pedal = Drive::read(input, p).gas.max(1);
            }
        }

        // Update golf swing paddle for Super Masters Golf / Dynamic Country Club.
        if self.profile.io_variant == IoVariant::Golf {
            let pad = input.pads[0];
            let axis = input.axes[0][1];
            if axis.abs() > 2048 {
                let mag = (i32::from(axis.abs()) * 0xBF / 32767).clamp(0, 0xBF);
                self.paddle_pos = mag as u8;
            } else if pad.has(ArcadePad::UP) || pad.has(ArcadePad::BTN2) {
                self.paddle_pos = self.paddle_pos.saturating_add(16).min(0xBF);
            } else {
                self.paddle_pos = self.paddle_pos.saturating_sub(32);
            }
        }
    }

    fn dial_delta(pad: ArcadePad, axis_x: i16, pointer_dx: f32) -> i16 {
        let mut delta = i32::from(axis_x) / 1024;
        if pad.has(ArcadePad::RIGHT) {
            delta += 15;
        }
        if pad.has(ArcadePad::LEFT) {
            delta -= 15;
        }
        if pointer_dx.abs() > 0.01 {
            delta += (pointer_dx * 24.0) as i32;
        }
        delta.clamp(-256, 256) as i16
    }

    // -----------------------------------------------------------------------
    // 68000 Bus Read / Write Handlers
    // -----------------------------------------------------------------------

    fn read_byte(&mut self, is_sub: bool, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a >> 16 {
            0x00..=0x07 => {
                let off = (a & 0x3FFFF) as usize;
                if is_sub { self.sub_ram[off] } else { self.main_rom[off] }
            }
            0x08..=0x0F => self.share_ram[(a & 0x3FFFF) as usize],
            0x10..=0x1F => self.main_rom[(a & 0x3FFFF) as usize],
            0x20..=0x3F => {
                let w = self.read_word_video_tile(a);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x40..=0x5F => {
                let w = self.read_word_pal_mixer(a);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x60..=0x7F => {
                let w = self.read_word_sprite(a);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x80..=0x9F => self.read_byte_io(a, at),
            0xA0..=0xAF => {
                let w = self.irq_r((a & 6) >> 1, at);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xB0..=0xB7 => {
                let w = if (a & 8) == 0 { self.fdc_r((a & 6) >> 1) } else { self.fdc_status_r() };
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0xB8..=0xBB | 0xC8..=0xCB => {
                if self.profile.has_romboard {
                    let bank = usize::from(self.curbank & 15);
                    let off = bank * 0x40000 + ((a & 0x3FFFF) as usize);
                    self.romboard.get(off).copied().unwrap_or(0xFF)
                } else {
                    0xFF
                }
            }
            0xBC..=0xBF | 0xCC..=0xCF => self.read_byte_misc_ctrl(a, at),
            0xC0..=0xC7 => self.read_byte_special_io(a),
            0xF0..=0xF7 => self.sub_ram[(a & 0x3FFFF) as usize],
            0xF8..=0xFF => self.share_ram[(a & 0x3FFFF) as usize],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, is_sub: bool, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a >> 16 {
            0x00..=0x07 => {
                let off = (a & 0x3FFFE) as usize;
                let mem = if is_sub { &self.sub_ram } else { &self.main_rom };
                u16::from_be_bytes([mem[off], mem[off + 1]])
            }
            0x08..=0x0F => {
                let off = (a & 0x3FFFE) as usize;
                u16::from_be_bytes([self.share_ram[off], self.share_ram[off + 1]])
            }
            0x10..=0x1F => {
                let off = (a & 0x3FFFE) as usize;
                u16::from_be_bytes([self.main_rom[off], self.main_rom[off + 1]])
            }
            0x20..=0x3F => self.read_word_video_tile(a),
            0x40..=0x5F => self.read_word_pal_mixer(a),
            0x60..=0x7F => self.read_word_sprite(a),
            0x80..=0x9F => {
                let hi = self.read_byte_io(a, at);
                let lo = self.read_byte_io(a | 1, at);
                u16::from_be_bytes([hi, lo])
            }
            0xA0..=0xAF => self.irq_r((a & 6) >> 1, at),
            0xB0..=0xB7 => {
                if (a & 8) == 0 {
                    self.fdc_r((a & 6) >> 1)
                } else {
                    self.fdc_status_r()
                }
            }
            0xB8..=0xBB | 0xC8..=0xCB => {
                if self.profile.has_romboard {
                    let bank = usize::from(self.curbank & 15);
                    let off = bank * 0x40000 + ((a & 0x3FFFE) as usize);
                    let hi = self.romboard.get(off).copied().unwrap_or(0xFF);
                    let lo = self.romboard.get(off + 1).copied().unwrap_or(0xFF);
                    u16::from_be_bytes([hi, lo])
                } else {
                    0xFFFF
                }
            }
            0xBC..=0xBF | 0xCC..=0xCF => {
                let lo = self.read_byte_misc_ctrl(a | 1, at);
                0xFF00 | u16::from(lo)
            }
            0xC0..=0xC7 => {
                let lo = self.read_byte_special_io(a | 1);
                0xFF00 | u16::from(lo)
            }
            0xF0..=0xF7 => {
                let off = (a & 0x3FFFE) as usize;
                u16::from_be_bytes([self.sub_ram[off], self.sub_ram[off + 1]])
            }
            0xF8..=0xFF => {
                let off = (a & 0x3FFFE) as usize;
                u16::from_be_bytes([self.share_ram[off], self.share_ram[off + 1]])
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, is_sub: bool, addr: u32, val: u8, at: u64) {
        let a = addr & 0x00FF_FFFF;
        let word_val = if (a & 1) == 0 { u16::from(val) << 8 } else { u16::from(val) };
        let mask = if (a & 1) == 0 { 0xFF00u16 } else { 0x00FFu16 };
        match a >> 16 {
            0x00..=0x07 => {
                if is_sub {
                    self.sub_ram[(a & 0x3FFFF) as usize] = val;
                }
            }
            0x08..=0x0F => {
                self.share_ram[(a & 0x3FFFF) as usize] = val;
            }
            0x20..=0x3F => self.write_word_video_tile(a & !1, word_val, mask),
            0x40..=0x5F => self.write_word_pal_mixer(a & !1, word_val, mask),
            0x60..=0x7F => self.write_word_sprite(a & !1, word_val, mask),
            0x80..=0x9F => self.write_byte_io(a, val, at),
            0xA0..=0xAF => self.irq_w((a & 6) >> 1, word_val, mask, at),
            0xB0..=0xB7 => {
                if (a & 8) == 0 {
                    self.fdc_w((a & 6) >> 1, word_val, mask);
                }
            }
            0xBC..=0xBF | 0xCC..=0xCF => self.write_byte_misc_ctrl(a, val, at),
            0xC0..=0xC7 => self.write_byte_special_io(a, val),
            0xF0..=0xF7 => {
                self.sub_ram[(a & 0x3FFFF) as usize] = val;
            }
            0xF8..=0xFF => {
                self.share_ram[(a & 0x3FFFF) as usize] = val;
            }
            _ => {}
        }
    }

    fn write_word(&mut self, is_sub: bool, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFE;
        match a >> 16 {
            0x00..=0x07 => {
                if is_sub {
                    let off = (a & 0x3FFFE) as usize;
                    let bytes = val.to_be_bytes();
                    self.sub_ram[off] = bytes[0];
                    self.sub_ram[off + 1] = bytes[1];
                }
            }
            0x08..=0x0F => {
                let off = (a & 0x3FFFE) as usize;
                let bytes = val.to_be_bytes();
                self.share_ram[off] = bytes[0];
                self.share_ram[off + 1] = bytes[1];
            }
            0x20..=0x3F => self.write_word_video_tile(a, val, 0xFFFF),
            0x40..=0x5F => self.write_word_pal_mixer(a, val, 0xFFFF),
            0x60..=0x7F => self.write_word_sprite(a, val, 0xFFFF),
            0x80..=0x9F => {
                self.write_byte_io(a, (val >> 8) as u8, at);
                self.write_byte_io(a | 1, val as u8, at);
            }
            0xA0..=0xAF => self.irq_w((a & 6) >> 1, val, 0xFFFF, at),
            0xB0..=0xB7 => {
                if (a & 8) == 0 {
                    self.fdc_w((a & 6) >> 1, val, 0xFFFF);
                }
            }
            0xBC..=0xBF | 0xCC..=0xCF => {
                self.write_byte_misc_ctrl(a | 1, val as u8, at);
            }
            0xC0..=0xC7 => {
                self.write_byte_special_io(a | 1, val as u8);
            }
            0xF0..=0xF7 => {
                let off = (a & 0x3FFFE) as usize;
                let bytes = val.to_be_bytes();
                self.sub_ram[off] = bytes[0];
                self.sub_ram[off + 1] = bytes[1];
            }
            0xF8..=0xFF => {
                let off = (a & 0x3FFFE) as usize;
                let bytes = val.to_be_bytes();
                self.share_ram[off] = bytes[0];
                self.share_ram[off + 1] = bytes[1];
            }
            _ => {}
        }
    }

    #[inline]
    fn read_word_video_tile(&self, a: u32) -> u16 {
        if (a & 0x08_0000) != 0 {
            self.char_ram[((a & 0x1_FFFE) >> 1) as usize]
        } else if (a & 0x06_0000) == 0 {
            self.tile_ram[((a & 0xFFFE) >> 1) as usize]
        } else {
            0xFFFF
        }
    }

    #[inline]
    fn write_word_video_tile(&mut self, a: u32, data: u16, mask: u16) {
        if (a & 0x08_0000) != 0 {
            let idx = ((a & 0x1_FFFE) >> 1) as usize;
            self.char_ram[idx] = (self.char_ram[idx] & !mask) | (data & mask);
        } else if (a & 0x06_0000) == 0 {
            let idx = ((a & 0xFFFE) >> 1) as usize;
            self.tile_ram[idx] = (self.tile_ram[idx] & !mask) | (data & mask);
        }
    }

    #[inline]
    fn read_word_pal_mixer(&self, a: u32) -> u16 {
        if (a & 0x4000) == 0 {
            self.palette_ram[((a & 0x3FFE) >> 1) as usize]
        } else {
            self.mixer_regs[((a & 0x1E) >> 1) as usize]
        }
    }

    #[inline]
    fn write_word_pal_mixer(&mut self, a: u32, data: u16, mask: u16) {
        if (a & 0x4000) == 0 {
            self.write_palette_word(((a & 0x3FFE) >> 1) as usize, data, mask);
        } else {
            let idx = ((a & 0x1E) >> 1) as usize;
            self.mixer_regs[idx] = (self.mixer_regs[idx] & !mask) | (data & mask);
        }
    }

    #[inline]
    fn read_word_sprite(&self, a: u32) -> u16 {
        if (a & 0x04_0000) == 0 { self.sprite_ram[((a & 0x3_FFFE) >> 1) as usize] } else { 0xFFFF }
    }

    #[inline]
    fn write_word_sprite(&mut self, a: u32, data: u16, mask: u16) {
        if (a & 0x04_0000) == 0 {
            let idx = ((a & 0x3_FFFE) >> 1) as usize;
            self.sprite_ram[idx] = (self.sprite_ram[idx] & !mask) | (data & mask);
        }
    }

    fn read_byte_io(&mut self, a: u32, at: u64) -> u8 {
        let low = a & 0x1FF;
        if low <= 0x3F {
            if (low & 1) != 0 {
                let reg = low >> 1;
                self.io_5296.read(reg, |p| self.read_io_port_in(p))
            } else {
                0xFF
            }
        } else if (0x100..=0x103).contains(&low) {
            if (low & 1) != 0 {
                self.catch_up_ym(at);
                let port = ((low - 0x100) >> 1) as u8;
                self.ym2151.read_port(port)
            } else {
                0xFF
            }
        } else {
            0xFF
        }
    }

    fn write_byte_io(&mut self, a: u32, val: u8, at: u64) {
        let low = a & 0x1FF;
        if low <= 0x3F {
            if (low & 1) != 0 {
                self.write_io_5296(low >> 1, val, at);
            }
        } else if (0x100..=0x103).contains(&low) && (low & 1) != 0 {
            self.catch_up_ym(at);
            if self.ym_reset_n {
                let port = ((low - 0x100) >> 1) as u8;
                self.ym2151.write_port(port, val);
                let ym_irq = self.ym2151.irq();
                if ym_irq != self.irq_yms {
                    self.irq_yms = ym_irq;
                    self.irq_dirty = true;
                }
            }
        }
    }

    fn read_byte_misc_ctrl(&self, a: u32, at: u64) -> u8 {
        match a & 7 {
            1 if self.profile.has_romboard => self.curbank,
            3 => self.frc_mode & 1,
            5 => self.frc_r(at),
            7 => self.mlatch,
            _ => 0xFF,
        }
    }

    fn write_byte_misc_ctrl(&mut self, a: u32, val: u8, at: u64) {
        match a & 7 {
            1 if self.profile.has_romboard => {
                self.curbank = val;
            }
            3 => self.frc_mode_w(val, at),
            5 => self.frc_w(),
            7 => self.mlatch_w(val),
            _ => {}
        }
    }

    fn read_byte_special_io(&mut self, a: u32) -> u8 {
        if (a & 1) == 0 {
            return 0xFF;
        }
        let low = a & 0x1F;
        if low < 0x08 && self.profile.upd4701_count >= 1 {
            return self.upd[0].read_xy(low >> 1);
        }
        if (0x08..0x10).contains(&low) && self.profile.upd4701_count >= 2 {
            return self.upd[1].read_xy((low - 0x08) >> 1);
        }
        if self.profile.has_adc {
            if (low & 0x13) == 0x11 {
                return self.adc[0].d7_r();
            }
            if (low & 0x13) == 0x13 {
                return self.adc[1].d7_r();
            }
        }
        0xFF
    }

    fn write_byte_special_io(&mut self, a: u32, val: u8) {
        if (a & 1) == 0 || !self.profile.has_adc {
            return;
        }
        let low = a & 0x1F;
        if (low & 0x13) == 0x11 {
            self.adc[0].select_w(val);
        } else if (low & 0x13) == 0x13 {
            self.adc[1].select_w(val);
        }
    }

    // -----------------------------------------------------------------------
    // Sega System 24 Video Renderer (315-5292 + 315-5293 + 315-5294 + 315-5242)
    // -----------------------------------------------------------------------

    fn render_scanlines(&mut self, y0: usize, y1: usize) {
        let y0 = y0.min(SCREEN_H);
        let y1 = y1.min(SCREEN_H);
        if y0 >= y1 {
            return;
        }

        // Display blanking (mixer register 13 bit 0).
        if (self.mixer_regs[13] & 1) != 0 {
            let start = y0 * SCREEN_W * 4;
            let end = y1 * SCREEN_W * 4;
            for px in self.rgba_buf[start..end].as_chunks_mut::<4>().0 {
                px[0] = 0;
                px[1] = 0;
                px[2] = 0;
                px[3] = 255;
            }
            return;
        }

        let px_start = y0 * SCREEN_W;
        let px_end = y1 * SCREEN_W;

        // Sort the 8 tilemap priority sub-layers and 4 sprite priority groups by mixer regs 0..11.
        const DEFAULT_PRI: [i8; 12] = [0, 1, 2, 3, 4, 5, 6, 7, -4, -3, -2, -1];
        let mut order: [usize; 12] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
        order.sort_by(|&l1, &l2| {
            let p1 = self.mixer_regs[l1] & 7;
            let p2 = self.mixer_regs[l2] & 7;
            if p1 != p2 { p1.cmp(&p2) } else { DEFAULT_PRI[l2].cmp(&DEFAULT_PRI[l1]) }
        });

        // Pass 1: collect only the low-priority layers needed to form the bottommost opaque cover.
        // Once a full-screen cover is reached (a special_mode even layer, or both complementary
        // halves of a standard window-masked pair), higher-priority layers in Pass 1 are 100%
        // overwritten and can be skipped.
        let mut pass1 = [0usize; 4];
        let mut pass1_len = 0usize;
        let mut seen_pair_mask = 0u8;
        let mut full_cover = false;
        for &layer in &order {
            if layer < 8 && (layer & 1) == 0 {
                let layer_idx = layer >> 1;
                let vscr = self.tile_ram[0x5004 + layer_idx];
                if (vscr & 0x8000) != 0 {
                    continue;
                }
                let ctrl = self.tile_ram[0x5004 + (layer_idx & 2)];
                let special_mode = (ctrl & 0x6000) >> 13;
                if special_mode != 0 && (layer_idx & 1) != 0 {
                    continue;
                }
                pass1[pass1_len] = layer;
                pass1_len += 1;
                if special_mode != 0 {
                    full_cover = true;
                    break;
                }
                seen_pair_mask |= 1u8 << layer_idx;
                if (seen_pair_mask & 0x03) == 0x03 || (seen_pair_mask & 0x0C) == 0x0C {
                    full_cover = true;
                    break;
                }
            }
        }

        if full_cover {
            self.pri_buf[px_start..px_end].fill(1);
        } else {
            self.pri_buf[px_start..px_end].fill(0);
            self.fb_idx[px_start..px_end].fill(0);
        }

        for &layer in pass1[..pass1_len].iter().rev() {
            self.draw_tile_layer(layer, None, 0, true, !full_cover, y0, y1);
        }

        // Pass 2: draw tilemap sub-layers in priority order and record sprite priority levels.
        // Adjacent sub-layers of the same hardware layer share `level` and have disjoint tiles,
        // so they can be drawn in a single pass.
        let mut spri = [0u8; 4];
        let mut level = 0u8;
        let mut oi = 0usize;
        while oi < 12 {
            let layer = order[oi];
            if layer < 8 {
                let write_pri = !(full_cover && level == 0);
                if oi + 1 < 12 && order[oi + 1] < 8 && (order[oi + 1] >> 1) == (layer >> 1) {
                    self.draw_tile_layer(layer, None, level, false, write_pri, y0, y1);
                    oi += 2;
                } else {
                    self.draw_tile_layer(
                        layer,
                        Some((layer & 1) as u8),
                        level,
                        false,
                        write_pri,
                        y0,
                        y1,
                    );
                    oi += 1;
                }
            } else {
                spri[layer - 8] = level;
                level += 1;
                oi += 1;
            }
        }

        // Pass 3: draw linked-list tile-based sprites against priority buffer.
        self.draw_sprites(&spri, y0, y1);

        // Pass 4: convert palette indices (with shadow/highlight bit 0x2000) to RGBA8888.
        let pal: &[[u8; 4]; PALETTE_ENTRIES * 2] = self.palette_rgba.as_slice().try_into().unwrap();
        let dst_pixels = self.rgba_buf[px_start * 4..px_end * 4].as_chunks_mut::<4>().0;
        for (dst, &idx_val) in dst_pixels.iter_mut().zip(&self.fb_idx[px_start..px_end]) {
            *dst = pal[usize::from(idx_val & 0x3FFF)];
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn draw_tile_span(
        tile_ram: &[u16],
        char_ram: &[u16; CHAR_RAM_WORDS],
        fb_row: &mut [u16],
        pri_row: &mut [u8],
        layer_idx: usize,
        map_y: usize,
        sx: usize,
        x_start: usize,
        x_end: usize,
        tpri_filter: Option<u8>,
        lpri: u8,
        opaque: bool,
        write_pri: bool,
    ) {
        let ty = (map_y >> 3) & 63;
        let fy = map_y & 7;
        let tile_row_base = (layer_idx << 12) | (ty << 6);
        let tile_row: &[u16; 64] = tile_ram[tile_row_base..tile_row_base + 64].try_into().unwrap();

        let mut x = x_start;
        while x < x_end {
            let map_x = (sx + x) & 0x1FF;
            let fx0 = map_x & 7;
            let span = (8 - fx0).min(x_end - x);
            let val = tile_row[(map_x >> 3) & 63];
            if let Some(want) = tpri_filter
                && (((val >> 15) & 1) as u8) != want
            {
                x += span;
                continue;
            }
            let code = usize::from(val & 0x0FFF);
            let pal_base = ((val >> 7) & 0xFF) << 4;
            let c_off = (code << 4) | (fy << 1);
            let w0 = char_ram[c_off];
            let w1 = char_ram[c_off | 1];
            if opaque {
                if (w0 | w1) == 0 {
                    fb_row[x..x + span].fill(pal_base);
                    if write_pri {
                        for p in &mut pri_row[x..x + span] {
                            *p |= lpri;
                        }
                    }
                } else if fx0 == 0 && span == 8 {
                    let fb8 = &mut fb_row[x..x + 8];
                    fb8[0] = pal_base | ((w0 >> 12) & 0xF);
                    fb8[1] = pal_base | ((w0 >> 8) & 0xF);
                    fb8[2] = pal_base | ((w0 >> 4) & 0xF);
                    fb8[3] = pal_base | (w0 & 0xF);
                    fb8[4] = pal_base | ((w1 >> 12) & 0xF);
                    fb8[5] = pal_base | ((w1 >> 8) & 0xF);
                    fb8[6] = pal_base | ((w1 >> 4) & 0xF);
                    fb8[7] = pal_base | (w1 & 0xF);
                    if write_pri {
                        for p in &mut pri_row[x..x + 8] {
                            *p |= lpri;
                        }
                    }
                } else {
                    let nibs = [
                        (w0 >> 12) & 0xF,
                        (w0 >> 8) & 0xF,
                        (w0 >> 4) & 0xF,
                        w0 & 0xF,
                        (w1 >> 12) & 0xF,
                        (w1 >> 8) & 0xF,
                        (w1 >> 4) & 0xF,
                        w1 & 0xF,
                    ];
                    for (dst, &pen) in fb_row[x..x + span].iter_mut().zip(&nibs[fx0..fx0 + span]) {
                        *dst = pal_base | pen;
                    }
                    if write_pri {
                        for p in &mut pri_row[x..x + span] {
                            *p |= lpri;
                        }
                    }
                }
            } else {
                if (w0 | w1) == 0 {
                    x += span;
                    continue;
                }
                if fx0 == 0 && span == 8 {
                    let fb8 = &mut fb_row[x..x + 8];
                    if write_pri {
                        let pri8 = &mut pri_row[x..x + 8];
                        if w0 != 0 {
                            let p0 = (w0 >> 12) & 0xF;
                            if p0 != 0 {
                                fb8[0] = pal_base | p0;
                                pri8[0] |= lpri;
                            }
                            let p1 = (w0 >> 8) & 0xF;
                            if p1 != 0 {
                                fb8[1] = pal_base | p1;
                                pri8[1] |= lpri;
                            }
                            let p2 = (w0 >> 4) & 0xF;
                            if p2 != 0 {
                                fb8[2] = pal_base | p2;
                                pri8[2] |= lpri;
                            }
                            let p3 = w0 & 0xF;
                            if p3 != 0 {
                                fb8[3] = pal_base | p3;
                                pri8[3] |= lpri;
                            }
                        }
                        if w1 != 0 {
                            let p4 = (w1 >> 12) & 0xF;
                            if p4 != 0 {
                                fb8[4] = pal_base | p4;
                                pri8[4] |= lpri;
                            }
                            let p5 = (w1 >> 8) & 0xF;
                            if p5 != 0 {
                                fb8[5] = pal_base | p5;
                                pri8[5] |= lpri;
                            }
                            let p6 = (w1 >> 4) & 0xF;
                            if p6 != 0 {
                                fb8[6] = pal_base | p6;
                                pri8[6] |= lpri;
                            }
                            let p7 = w1 & 0xF;
                            if p7 != 0 {
                                fb8[7] = pal_base | p7;
                                pri8[7] |= lpri;
                            }
                        }
                    } else {
                        if w0 != 0 {
                            let p0 = (w0 >> 12) & 0xF;
                            if p0 != 0 {
                                fb8[0] = pal_base | p0;
                            }
                            let p1 = (w0 >> 8) & 0xF;
                            if p1 != 0 {
                                fb8[1] = pal_base | p1;
                            }
                            let p2 = (w0 >> 4) & 0xF;
                            if p2 != 0 {
                                fb8[2] = pal_base | p2;
                            }
                            let p3 = w0 & 0xF;
                            if p3 != 0 {
                                fb8[3] = pal_base | p3;
                            }
                        }
                        if w1 != 0 {
                            let p4 = (w1 >> 12) & 0xF;
                            if p4 != 0 {
                                fb8[4] = pal_base | p4;
                            }
                            let p5 = (w1 >> 8) & 0xF;
                            if p5 != 0 {
                                fb8[5] = pal_base | p5;
                            }
                            let p6 = (w1 >> 4) & 0xF;
                            if p6 != 0 {
                                fb8[6] = pal_base | p6;
                            }
                            let p7 = w1 & 0xF;
                            if p7 != 0 {
                                fb8[7] = pal_base | p7;
                            }
                        }
                    }
                } else {
                    let nibs = [
                        (w0 >> 12) & 0xF,
                        (w0 >> 8) & 0xF,
                        (w0 >> 4) & 0xF,
                        w0 & 0xF,
                        (w1 >> 12) & 0xF,
                        (w1 >> 8) & 0xF,
                        (w1 >> 4) & 0xF,
                        w1 & 0xF,
                    ];
                    if write_pri {
                        for ((df, dp), &pen) in fb_row[x..x + span]
                            .iter_mut()
                            .zip(pri_row[x..x + span].iter_mut())
                            .zip(&nibs[fx0..fx0 + span])
                        {
                            if pen != 0 {
                                *df = pal_base | pen;
                                *dp |= lpri;
                            }
                        }
                    } else {
                        for (df, &pen) in fb_row[x..x + span].iter_mut().zip(&nibs[fx0..fx0 + span])
                        {
                            if pen != 0 {
                                *df = pal_base | pen;
                            }
                        }
                    }
                }
            }
            x += span;
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tile_layer(
        &mut self,
        layer: usize,
        tpri_filter: Option<u8>,
        lpri_shift: u8,
        opaque: bool,
        write_pri: bool,
        y0: usize,
        y1: usize,
    ) {
        let layer_idx = layer >> 1;
        let lpri = 1u8 << lpri_shift;

        let hscr = self.tile_ram[0x5000 + layer_idx];
        let vscr = self.tile_ram[0x5004 + layer_idx];
        let ctrl = self.tile_ram[0x5004 + (layer_idx & 2)];

        // Layer disabled.
        if (vscr & 0x8000) != 0 {
            return;
        }

        let char_ram: &[u16; CHAR_RAM_WORDS] = self.char_ram.as_slice().try_into().unwrap();
        let special_mode = (ctrl & 0x6000) >> 13;
        if special_mode != 0 {
            if (layer_idx & 1) != 0 {
                return;
            }
            let hscr_line = (hscr & 0x8000) != 0;
            let hscrtb_base = 0x4000 + 0x200 * layer_idx;
            let neg_vscr = 0u16.wrapping_sub(vscr);
            let split_y = usize::from(neg_vscr & 0x1FF);
            let base_v_layer = if (neg_vscr & 0x200) == 0 { layer_idx ^ 1 } else { layer_idx };

            for y in y0..y1 {
                let map_y = (usize::from(vscr) + y) & 0x1FF;
                let row_off = y * SCREEN_W;
                let line_hscr = if hscr_line { self.tile_ram[hscrtb_base + y] } else { hscr };
                let sx = usize::from(0u16.wrapping_sub(line_hscr) & 0x1FF);
                let fb_row = &mut self.fb_idx[row_off..row_off + SCREEN_W];
                let pri_row = &mut self.pri_buf[row_off..row_off + SCREEN_W];

                if special_mode == 1 {
                    let cur_l = if y >= split_y { base_v_layer ^ 1 } else { base_v_layer };
                    Self::draw_tile_span(
                        &self.tile_ram,
                        char_ram,
                        fb_row,
                        pri_row,
                        cur_l,
                        map_y,
                        sx,
                        0,
                        SCREEN_W,
                        tpri_filter,
                        lpri,
                        opaque,
                        write_pri,
                    );
                } else {
                    let split_x = usize::from(line_hscr & 0x1FF).min(SCREEN_W);
                    let left_l = if (line_hscr & 0x200) == 0 { layer_idx ^ 1 } else { layer_idx };
                    let right_l = left_l ^ 1;
                    if split_x > 0 {
                        Self::draw_tile_span(
                            &self.tile_ram,
                            char_ram,
                            fb_row,
                            pri_row,
                            left_l,
                            map_y,
                            sx,
                            0,
                            split_x,
                            tpri_filter,
                            lpri,
                            opaque,
                            write_pri,
                        );
                    }
                    if split_x < SCREEN_W {
                        Self::draw_tile_span(
                            &self.tile_ram,
                            char_ram,
                            fb_row,
                            pri_row,
                            right_l,
                            map_y,
                            sx,
                            split_x,
                            SCREEN_W,
                            tpri_filter,
                            lpri,
                            opaque,
                            write_pri,
                        );
                    }
                }
            }
            return;
        }

        // Standard window-masked tilemap pair mode (62 blocks of 8 pixels packed into 4 u16s).
        const ALL_BLOCKS_MASK: u64 = !3u64;
        let win = (layer_idx & 1) != 0;
        let mask_base = if (layer_idx & 2) != 0 { 0x6800 } else { 0x6000 };
        let hscr_line = (hscr & 0x8000) != 0;
        let hscrtb_base = 0x4000 + 0x200 * layer_idx;
        let fixed_sx = usize::from(0u16.wrapping_sub(hscr) & 0x1FF);

        for y in y0..y1 {
            let mask_row = mask_base + y * 4;
            let raw_mask = (u64::from(self.tile_ram[mask_row]) << 48)
                | (u64::from(self.tile_ram[mask_row + 1]) << 32)
                | (u64::from(self.tile_ram[mask_row + 2]) << 16)
                | u64::from(self.tile_ram[mask_row + 3]);
            let visible_bits = (if win { raw_mask } else { !raw_mask }) & ALL_BLOCKS_MASK;
            if visible_bits == 0 {
                continue;
            }

            let map_y = (usize::from(vscr) + y) & 0x1FF;
            let sx = if hscr_line {
                usize::from(0u16.wrapping_sub(self.tile_ram[hscrtb_base + y]) & 0x1FF)
            } else {
                fixed_sx
            };
            let row_off = y * SCREEN_W;
            let fb_row = &mut self.fb_idx[row_off..row_off + SCREEN_W];
            let pri_row = &mut self.pri_buf[row_off..row_off + SCREEN_W];

            if visible_bits == ALL_BLOCKS_MASK {
                Self::draw_tile_span(
                    &self.tile_ram,
                    char_ram,
                    fb_row,
                    pri_row,
                    layer_idx,
                    map_y,
                    sx,
                    0,
                    SCREEN_W,
                    tpri_filter,
                    lpri,
                    opaque,
                    write_pri,
                );
            } else {
                let mut bits = visible_bits;
                while bits != 0 {
                    let start_block = bits.leading_zeros() as usize;
                    let run_len = (bits << start_block).leading_ones() as usize;
                    let end_block = start_block + run_len;
                    Self::draw_tile_span(
                        &self.tile_ram,
                        char_ram,
                        fb_row,
                        pri_row,
                        layer_idx,
                        map_y,
                        sx,
                        start_block * 8,
                        end_block * 8,
                        tpri_filter,
                        lpri,
                        opaque,
                        write_pri,
                    );
                    bits &= u64::MAX >> end_block;
                }
            }
        }
    }

    #[inline(always)]
    #[allow(clippy::too_many_arguments)]
    fn blit_s24_spr_tile_1x(
        w_a: u16,
        w_b: u16,
        flipx: bool,
        zero_is_trans: bool,
        colors: &[u16; 16],
        pm: &[u8; 16],
        fb8: &mut [u16; 8],
        pri8: &mut [u8; 8],
    ) {
        #[inline(always)]
        fn plot(raw_c: usize, colors: &[u16; 16], pm: &[u8; 16], f: &mut u16, p: &mut u8) {
            let col = colors[raw_c];
            if col != 0 && (*p & pm[raw_c]) == 0 {
                if col == 1 {
                    *f |= 0x2000;
                } else {
                    *f = col;
                }
                *p = 0xFF;
            }
        }
        if !flipx {
            if !zero_is_trans || w_a != 0 {
                plot(usize::from((w_a >> 12) & 0xF), colors, pm, &mut fb8[0], &mut pri8[0]);
                plot(usize::from((w_a >> 8) & 0xF), colors, pm, &mut fb8[1], &mut pri8[1]);
                plot(usize::from((w_a >> 4) & 0xF), colors, pm, &mut fb8[2], &mut pri8[2]);
                plot(usize::from(w_a & 0xF), colors, pm, &mut fb8[3], &mut pri8[3]);
            }
            if !zero_is_trans || w_b != 0 {
                plot(usize::from((w_b >> 12) & 0xF), colors, pm, &mut fb8[4], &mut pri8[4]);
                plot(usize::from((w_b >> 8) & 0xF), colors, pm, &mut fb8[5], &mut pri8[5]);
                plot(usize::from((w_b >> 4) & 0xF), colors, pm, &mut fb8[6], &mut pri8[6]);
                plot(usize::from(w_b & 0xF), colors, pm, &mut fb8[7], &mut pri8[7]);
            }
        } else {
            if !zero_is_trans || w_b != 0 {
                plot(usize::from(w_b & 0xF), colors, pm, &mut fb8[0], &mut pri8[0]);
                plot(usize::from((w_b >> 4) & 0xF), colors, pm, &mut fb8[1], &mut pri8[1]);
                plot(usize::from((w_b >> 8) & 0xF), colors, pm, &mut fb8[2], &mut pri8[2]);
                plot(usize::from((w_b >> 12) & 0xF), colors, pm, &mut fb8[3], &mut pri8[3]);
            }
            if !zero_is_trans || w_a != 0 {
                plot(usize::from(w_a & 0xF), colors, pm, &mut fb8[4], &mut pri8[4]);
                plot(usize::from((w_a >> 4) & 0xF), colors, pm, &mut fb8[5], &mut pri8[5]);
                plot(usize::from((w_a >> 8) & 0xF), colors, pm, &mut fb8[6], &mut pri8[6]);
                plot(usize::from((w_a >> 12) & 0xF), colors, pm, &mut fb8[7], &mut pri8[7]);
            }
        }
    }

    fn draw_sprites(&mut self, spri: &[u8; 4], y0: usize, y1: usize) {
        let mut pmt = [0u8; 4];
        for i in 0..4 {
            pmt[i] = (0xFFu16 << (1 + spri[3 - i])) as u8;
        }

        let spr_ram: &[u16; SPRITE_RAM_WORDS] = self.sprite_ram.as_slice().try_into().unwrap();
        let fb_idx = &mut self.fb_idx;
        let pri_buf = &mut self.pri_buf;

        self.spr_stack.clear();
        let mut curspr = 0usize;
        let mut cclip: Option<usize> = None;
        for _ in 0..0x2000 {
            let base = curspr << 3;
            let w0 = spr_ram[base];
            if curspr == 0 && w0 == 0 {
                break;
            }
            let spr_type = w0 & 0xC000;
            curspr = usize::from(w0 & 0x1FFF);
            if spr_type == 0xC000 {
                break;
            }
            if spr_type == 0x8000 {
                continue;
            }
            if spr_type == 0x4000 {
                cclip = Some(base);
                continue;
            }
            self.spr_stack.push((base, cclip));
            if curspr == 0 {
                break;
            }
        }

        let clip_min_y = y0 as i32;
        let clip_max_y = (y1 as i32) - 1;
        let clip_min_x = 0i32;
        let clip_max_x = (SCREEN_W as i32) - 1;

        for &(base, clip_base) in self.spr_stack.iter().rev() {
            let w0 = spr_ram[base];
            let w1 = spr_ram[base + 1];
            let w2 = spr_ram[base + 2];
            let w3 = spr_ram[base + 3];
            let w4 = spr_ram[base + 4];
            let w5 = spr_ram[base + 5];

            let (min_x, max_x, min_y, max_y, clip_first, clip_last) = if let Some(cb) = clip_base {
                let c1 = spr_ram[cb + 1];
                let c2 = i32::from(spr_ram[cb + 2] & 511);
                let c3 = i32::from(spr_ram[cb + 3] & 511);
                let c4 = i32::from(spr_ram[cb + 4] & 511);
                let c5 = i32::from(spr_ram[cb + 5] & 511);
                let reverse_y = (c1 & 0x2000) != 0;
                let mx0 = clip_min_x.max(c3 - 8);
                let mx1 = clip_max_x.min(c5 - 8);
                if reverse_y {
                    (mx0, mx1, clip_min_y, clip_max_y, c2 - 1, c4 + 1)
                } else {
                    let my0 = clip_min_y.max(c2);
                    let my1 = clip_max_y.min(c4);
                    (mx0, mx1, my0, my1, my1, my0)
                }
            } else {
                (clip_min_x, clip_max_x, clip_min_y, clip_max_y, clip_max_y, clip_min_y)
            };

            if min_x > max_x || min_y > max_y {
                continue;
            }

            let (mut zoomx, mut zoomy) = if (w0 & 0x2000) == 0 {
                let z = i32::from(w1 & 0xFF);
                (z, z)
            } else {
                (i32::from(w1 >> 8), i32::from(w1 & 0xFF))
            };
            if zoomx == 0 {
                zoomx = 0x3F;
            }
            if zoomy == 0 {
                zoomy = 0x3F;
            }
            zoomx += 1;
            zoomy += 1;

            let mut x = i32::from(w5 & 0x0FFF);
            if (x & 0x800) != 0 {
                x -= 0x1000;
            }
            x -= 8;
            let flipx = (w5 & 0x8000) != 0;
            let sx = 1usize << ((w5 & 0x7000) >> 12);

            let mut y = i32::from(w4 & 0x0FFF);
            if (y & 0x800) != 0 {
                y -= 0x1000;
            }
            let flipy = (w4 & 0x8000) != 0;
            let sy = 1usize << ((w4 & 0x7000) >> 12);

            // O(1) whole-sprite bounding box rejection against current clip rectangle.
            let total_h = (0x20 + (sy as i32) * 8 * zoomy) >> 6;
            if total_h == 0 || y > max_y || y + total_h - 1 < min_y {
                continue;
            }
            let total_w = (0x20 + (sx as i32) * 8 * zoomx) >> 6;
            if total_w == 0 || x > max_x || x + total_w - 1 < min_x {
                continue;
            }

            let pix_base = usize::from(w3 & 0x3FFF) * 8;
            let mut colors = [0u16; 16];
            let mut pm = [0u8; 16];
            let mut any_visible = false;
            for px in 0..8 {
                let pair = spr_ram[(pix_base + px) & 0x1FFFF];
                let c_hi = (pair >> 8) as u8;
                pm[px * 2] = pmt[usize::from(c_hi >> 6)];
                colors[px * 2] = if c_hi > 1 { 0x1000 | u16::from(c_hi) } else { u16::from(c_hi) };
                if c_hi != 0 {
                    any_visible = true;
                }

                let c_lo = (pair & 0xFF) as u8;
                pm[px * 2 + 1] = pmt[usize::from(c_lo >> 6)];
                colors[px * 2 + 1] =
                    if c_lo > 1 { 0x1000 | u16::from(c_lo) } else { u16::from(c_lo) };
                if c_lo != 0 {
                    any_visible = true;
                }
            }
            if !any_visible {
                continue;
            }
            let zero_is_trans = colors[0] == 0;

            let offset = usize::from(w2 & 0x7FFF) * 0x10;
            let mut ymod = 0x20i32;

            for py in 0..sy {
                let y_tile_total = ymod + 8 * zoomy;
                let row_h = y_tile_total >> 6;
                let next_y = y + row_h;
                let next_ymod = y_tile_total & 0x3F;
                if row_h == 0 || y > max_y || next_y - 1 < min_y {
                    y = next_y;
                    ymod = next_ymod;
                    continue;
                }

                let ty = if flipy { sy - py - 1 } else { py };
                let row_tile_base = 0x10 * sx * ty + if flipy { 14 } else { 0 };
                let mut xmod1 = 0x20i32;
                let mut xpos1 = x;

                for px in 0..sx {
                    let x_tile_total = xmod1 + 8 * zoomx;
                    let tile_w = x_tile_total >> 6;
                    let next_xpos1 = xpos1 + tile_w;
                    let next_xmod1 = x_tile_total & 0x3F;
                    if tile_w == 0 || xpos1 > max_x || next_xpos1 - 1 < min_x {
                        xpos1 = next_xpos1;
                        xmod1 = next_xmod1;
                        continue;
                    }

                    let tx = if flipx { sx - px - 1 } else { px };
                    let mut newoffset = offset.wrapping_add(0x10 * tx + row_tile_base);
                    let mut ymod1 = ymod;
                    let mut ypos1 = y;
                    let fast_1x = zoomx == 0x40 && xpos1 >= min_x && xpos1 + 7 <= max_x;

                    for _zy in 0..8 {
                        let y_step_total = ymod1 + zoomy;
                        let y_count = y_step_total >> 6;
                        ymod1 = y_step_total & 0x3F;
                        if y_count > 0 {
                            let ry0 = ypos1;
                            let ry1 = ypos1 + y_count - 1;
                            if ry1 >= min_y && ry0 <= max_y {
                                let w_a = spr_ram[newoffset & 0x1FFFF];
                                let w_b = spr_ram[newoffset.wrapping_add(1) & 0x1FFFF];
                                if !zero_is_trans || (w_a | w_b) != 0 {
                                    let vis_y0 = ry0.max(min_y);
                                    let vis_y1 = ry1.min(max_y);
                                    if fast_1x {
                                        let x0 = xpos1 as usize;
                                        for ry in vis_y0..=vis_y1 {
                                            if ry <= clip_first || ry >= clip_last {
                                                let base_px = (ry as usize) * SCREEN_W + x0;
                                                let fb8: &mut [u16; 8] = (&mut fb_idx
                                                    [base_px..base_px + 8])
                                                    .try_into()
                                                    .unwrap();
                                                let pri8: &mut [u8; 8] = (&mut pri_buf
                                                    [base_px..base_px + 8])
                                                    .try_into()
                                                    .unwrap();
                                                Self::blit_s24_spr_tile_1x(
                                                    w_a,
                                                    w_b,
                                                    flipx,
                                                    zero_is_trans,
                                                    &colors,
                                                    &pm,
                                                    fb8,
                                                    pri8,
                                                );
                                            }
                                        }
                                    } else {
                                        let nibs: [usize; 8] = if !flipx {
                                            [
                                                usize::from((w_a >> 12) & 0xF),
                                                usize::from((w_a >> 8) & 0xF),
                                                usize::from((w_a >> 4) & 0xF),
                                                usize::from(w_a & 0xF),
                                                usize::from((w_b >> 12) & 0xF),
                                                usize::from((w_b >> 8) & 0xF),
                                                usize::from((w_b >> 4) & 0xF),
                                                usize::from(w_b & 0xF),
                                            ]
                                        } else {
                                            [
                                                usize::from(w_b & 0xF),
                                                usize::from((w_b >> 4) & 0xF),
                                                usize::from((w_b >> 8) & 0xF),
                                                usize::from((w_b >> 12) & 0xF),
                                                usize::from(w_a & 0xF),
                                                usize::from((w_a >> 4) & 0xF),
                                                usize::from((w_a >> 8) & 0xF),
                                                usize::from((w_a >> 12) & 0xF),
                                            ]
                                        };
                                        for ry in vis_y0..=vis_y1 {
                                            if ry <= clip_first || ry >= clip_last {
                                                let row_off = (ry as usize) * SCREEN_W;
                                                let mut xmod2 = xmod1;
                                                let mut xpos2 = xpos1;
                                                for raw_c in nibs {
                                                    let x_step_total = xmod2 + zoomx;
                                                    let x_count = x_step_total >> 6;
                                                    xmod2 = x_step_total & 0x3F;
                                                    if x_count > 0 {
                                                        let col = colors[raw_c];
                                                        if col != 0 {
                                                            let pmask = pm[raw_c];
                                                            let x_lo = xpos2.max(min_x);
                                                            let x_hi =
                                                                (xpos2 + x_count - 1).min(max_x);
                                                            if x_lo <= x_hi {
                                                                let lo = row_off + (x_lo as usize);
                                                                let hi =
                                                                    row_off + (x_hi as usize) + 1;
                                                                let fb_s = &mut fb_idx[lo..hi];
                                                                let pri_s = &mut pri_buf[lo..hi];
                                                                if col == 1 {
                                                                    for (f, p) in fb_s
                                                                        .iter_mut()
                                                                        .zip(pri_s.iter_mut())
                                                                    {
                                                                        if (*p & pmask) == 0 {
                                                                            *f |= 0x2000;
                                                                            *p = 0xFF;
                                                                        }
                                                                    }
                                                                } else {
                                                                    for (f, p) in fb_s
                                                                        .iter_mut()
                                                                        .zip(pri_s.iter_mut())
                                                                    {
                                                                        if (*p & pmask) == 0 {
                                                                            *f = col;
                                                                            *p = 0xFF;
                                                                        }
                                                                    }
                                                                }
                                                            }
                                                        }
                                                        xpos2 += x_count;
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            ypos1 += y_count;
                        }
                        if flipy {
                            newoffset = newoffset.wrapping_sub(2);
                        } else {
                            newoffset = newoffset.wrapping_add(2);
                        }
                    }

                    xpos1 = next_xpos1;
                    xmod1 = next_xmod1;
                }
                y = next_y;
                ymod = next_ymod;
            }
        }
    }
}

/// Bus adapter exposing [`S24Board`] to one of the two 68000 CPUs (`is_sub = false/true`).
struct CpuBus<'a> {
    board: &'a mut S24Board,
    is_sub: bool,
    time_base: u64,
    time_limit: u64,
    slow_sub: bool,
}

impl CpuBus<'_> {
    #[inline]
    fn wall_cycle(&self, at: u64) -> u64 {
        if self.slow_sub {
            let delta = at.saturating_sub(self.time_base);
            self.time_base.saturating_add((delta * 10) / 7).min(self.time_limit)
        } else {
            at
        }
    }
}

impl M68kBus for CpuBus<'_> {
    #[inline]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let wc = self.wall_cycle(at);
        self.board.read_byte(self.is_sub, addr, wc)
    }

    #[inline]
    fn read_word(&mut self, addr: u32, at: u64) -> u16 {
        let wc = self.wall_cycle(at);
        self.board.read_word(self.is_sub, addr, wc)
    }

    #[inline]
    fn fetch_byte(&mut self, addr: u32, at: u64) -> u8 {
        if self.is_sub && self.board.sub_fd1094.is_some() {
            let a = addr & 0x00FF_FFFF;
            if a < 0x10_0000 {
                let wc = self.wall_cycle(at);
                let raw = self.board.read_word(true, a & !1, wc);
                if let Some(fd) = &self.board.sub_fd1094 {
                    let word = fd.decrypt_fetch(a & !1, raw);
                    return if (a & 1) == 0 { (word >> 8) as u8 } else { word as u8 };
                }
            }
        }
        self.read_byte(addr, at)
    }

    #[inline]
    fn fetch_word(&mut self, addr: u32, at: u64) -> u16 {
        let wc = self.wall_cycle(at);
        let raw = self.board.read_word(self.is_sub, addr, wc);
        if self.is_sub
            && let Some(fd) = &mut self.board.sub_fd1094
        {
            let a = addr & 0x00FF_FFFF;
            let word = if a < 0x10_0000 { fd.decrypt_fetch_cached(a, raw) } else { raw };
            fd.observe_fetch(a, word);
            return word;
        }
        raw
    }

    #[inline]
    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        let wc = self.wall_cycle(at);
        self.board.write_byte(self.is_sub, addr, val, wc);
    }

    #[inline]
    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        let wc = self.wall_cycle(at);
        self.board.write_word(self.is_sub, addr, val, wc);
    }

    #[inline]
    fn ipl(&mut self, at: u64) -> u8 {
        let wc = self.wall_cycle(at);
        self.board.catch_up_peripherals(wc);
        self.board.effective_ipl(self.is_sub)
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.effective_ipl(self.is_sub) != 0 {
            at
        } else if self.slow_sub {
            let ev = self.board.next_event_cycle();
            if ev == u64::MAX {
                u64::MAX
            } else {
                let wc = self.wall_cycle(at);
                let rem_wall = ev.saturating_sub(wc);
                at.saturating_add((rem_wall * 7) / 10)
            }
        } else {
            self.board.next_event_cycle().max(at)
        }
    }

    #[inline]
    fn acknowledge_interrupt(&mut self, _level: u8, _at: u64) -> Option<u8> {
        if self.is_sub
            && let Some(fd) = &mut self.board.sub_fd1094
        {
            fd.on_irq();
        }
        None
    }

    #[inline]
    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let hi = (addr >> 16) & 0xFF;
        matches!(hi, 0x80..=0xAF | 0xBC..=0xBF | 0xCC..=0xCF)
    }
}

/// Sega System 24 arcade board driver.
pub struct SegaS24Driver {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    sub_cpu: M68kCpu,
    board: S24Board,
    audio_mixer: AudioMixer,
    /// A frame has run since power on: the scanline timer's first line is 0, so the first
    /// frame's VBLANK raises nothing (MAME `configure_scanline`).
    started: bool,
}

impl SegaS24Driver {
    fn from_parts(
        desc: &'static RomSetDesc,
        config: &DriverConfig,
        main_rom: Vec<u8>,
        romboard: Vec<u8>,
        floppy: Vec<u8>,
        sub_key: Option<&[u8]>,
    ) -> Self {
        let profile = select_profile(desc.shortname, !floppy.is_empty(), !romboard.is_empty());
        let board = S24Board::new(profile, *config, main_rom, romboard, floppy, sub_key);

        let mut driver = Self {
            desc,
            main_cpu: M68kCpu::new(),
            sub_cpu: M68kCpu::new(),
            board,
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            started: false,
        };
        driver.reset();
        driver
    }

    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let desc = rom_set.desc;
        let layout = find_rom_layout(desc.shortname);
        let unpacked = unpack_set_roms(rom_set, layout);

        let main_rom = unpacked.get("maincpu").cloned().unwrap_or_default();
        let romboard = unpacked.get("romboard").cloned().unwrap_or_default();
        let floppy = unpacked.get("floppy").cloned().unwrap_or_default();
        let sub_key = unpacked.get("subcpu:key").map(Vec::as_slice);

        Self::from_parts(desc, config, main_rom, romboard, floppy, sub_key)
    }

    fn reset_sub_cpu(&mut self, at: u64) {
        self.sub_cpu = M68kCpu::new();
        self.sub_cpu.set_cycles(at);
        if let Some(fd) = &mut self.board.sub_fd1094 {
            fd.reset();
        }
        {
            let mut bus = CpuBus {
                board: &mut self.board,
                is_sub: true,
                time_base: at,
                time_limit: at,
                slow_sub: false,
            };
            self.sub_cpu.reset(&mut bus);
        }
        if let Some(fd) = &self.board.sub_fd1094 {
            let (ssp, pc) = fd.decrypt_reset_vectors(&self.board.sub_ram);
            self.sub_cpu.ssp = ssp;
            self.sub_cpu.pc = pc;
        }
        self.sub_cpu.invalidate_irq_cache();
    }

    fn run_quantum(&mut self, start_cycle: u64, end_cycle: u64) {
        // Step main CPU up to end_cycle (breaking immediately if it toggles sub-CPU reset).
        while self.main_cpu.cycles() < end_cycle {
            let mut bus = CpuBus {
                board: &mut self.board,
                is_sub: false,
                time_base: start_cycle,
                time_limit: end_cycle,
                slow_sub: false,
            };
            self.main_cpu.step(&mut bus);
            if bus.board.irq_dirty {
                bus.board.irq_dirty = false;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            }
            if bus.board.pending_sub_reset {
                let reset_at = self.main_cpu.cycles();
                bus.board.pending_sub_reset = false;
                self.reset_sub_cpu(reset_at);
            }
        }

        // Step sub CPU if unhalted.
        if !self.board.sub_halted {
            let slow_sub =
                self.board.profile.is_gground && start_cycle < self.board.gground_slow_until;
            let sub_start = self.sub_cpu.cycles();
            let sub_target = if slow_sub {
                let span = end_cycle.saturating_sub(start_cycle);
                let num = span * 7 + self.board.gground_sub_rem;
                let sub_budget = num / 10;
                self.board.gground_sub_rem = num % 10;
                sub_start.saturating_add(sub_budget)
            } else {
                end_cycle
            };

            let has_fd = self.board.sub_fd1094.is_some();
            if has_fd {
                while self.sub_cpu.cycles() < sub_target {
                    let pc = self.sub_cpu.pc;
                    if let Some(fd) = &mut self.board.sub_fd1094 {
                        fd.begin_instruction(pc);
                    }
                    let mut sbus = CpuBus {
                        board: &mut self.board,
                        is_sub: true,
                        time_base: sub_start,
                        time_limit: end_cycle,
                        slow_sub,
                    };
                    self.sub_cpu.step(&mut sbus);
                    if let Some(fd) = &mut sbus.board.sub_fd1094 {
                        fd.end_instruction();
                    }
                    if sbus.board.irq_dirty {
                        sbus.board.irq_dirty = false;
                        self.main_cpu.invalidate_irq_cache();
                        self.sub_cpu.invalidate_irq_cache();
                    }
                }
            } else {
                let mut sbus = CpuBus {
                    board: &mut self.board,
                    is_sub: true,
                    time_base: sub_start,
                    time_limit: end_cycle,
                    slow_sub,
                };
                while self.sub_cpu.cycles() < sub_target {
                    self.sub_cpu.step(&mut sbus);
                    if sbus.board.irq_dirty {
                        sbus.board.irq_dirty = false;
                        self.main_cpu.invalidate_irq_cache();
                        self.sub_cpu.invalidate_irq_cache();
                    }
                }
            }

            if slow_sub {
                let overshoot = self.sub_cpu.cycles().saturating_sub(sub_target);
                self.sub_cpu.set_cycles(end_cycle.saturating_add(overshoot));
            }
        } else {
            self.sub_cpu.set_cycles(end_cycle);
        }

        // Catch up peripherals to end_cycle.
        self.board.catch_up_peripherals(end_cycle);
        if self.board.irq_dirty {
            self.board.irq_dirty = false;
            self.main_cpu.invalidate_irq_cache();
            self.sub_cpu.invalidate_irq_cache();
        }
        self.board.board_cycle = end_cycle;
    }
}

impl ArcadeDriver for SegaS24Driver {
    fn control_hints(&self) -> Vec<ControlHint> {
        if self.board.profile.io_variant == IoVariant::Hotrod {
            crate::drive::hints(Shifter::None, false, &[])
        } else {
            Vec::new()
        }
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let sub_desc =
            if self.board.sub_fd1094.is_some() { "FD1094 (10 MHz)" } else { "68000 (10 MHz)" };
        let media = match (self.board.profile.track_size > 0, self.board.profile.has_romboard) {
            (true, true) => "Floppy + ROM Board",
            (true, false) => "Floppy",
            (false, true) => "ROM Board",
            (false, false) => "BIOS Only",
        };
        format!(
            "Sega System 24: 68000 (10 MHz) + {sub_desc}, YM2151 (4 MHz) + 8-bit DAC, {media}, 496x384 segaic24"
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_frame_inputs(input);
        self.board.render_audio = render_audio;
        self.board.ym_buf.clear();
        self.board.dac_buf.clear();

        let mut rendered_lines = 0usize;
        let frame_start = self.board.board_cycle;

        // A frame starts at VBLANK, line 384 (`crate::frame`).
        let started = std::mem::replace(&mut self.started, true);
        for i in 0..TOTAL_SCANLINES {
            let line = (SCREEN_H + i) % TOTAL_SCANLINES;
            let line_start = frame_start + (i as u64) * CYCLES_PER_LINE;
            let line_end = line_start + CYCLES_PER_LINE;

            // Scanline boundary interrupts (exact match to MAME segas24.cpp irq_vbl).
            if line == 0 {
                self.board.irq_timer_sync(line_start);
                self.board.check_timer_overflow();
                self.board.irq_vsynctime = line_start;
                self.board.irq_synctime = line_start;
                self.board.schedule_next_timer(line_start);
                self.board.irq_sprite = true;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            } else if line == 1 {
                self.board.irq_sprite = false;
                self.board.irq_vblank = false;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            } else if line == SCREEN_H && started {
                self.board.irq_timer_sync(line_start);
                self.board.check_timer_overflow();
                self.board.irq_vsynctime = line_start;
                self.board.irq_synctime = line_start;
                self.board.schedule_next_timer(line_start);
                self.board.irq_vblank = true;
                self.board.fdc_index_count = (self.board.fdc_index_count + 1) % FDC_INDEX_FRAMES;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            } else if line == SCREEN_H + 1 {
                self.board.irq_sprite = false;
                self.board.irq_vblank = false;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            }

            // Step dual CPUs across the scanline in tight event-aligned quanta.
            let mut cur = line_start;
            while cur < line_end {
                let next_ev = self.board.next_event_cycle();
                let target = line_end.min(cur + MAX_QUANTUM_CYCLES).min(next_ev.max(cur + 1));
                self.run_quantum(cur, target);

                if render_video && self.board.partial_render_needed {
                    self.board.partial_render_needed = false;
                    if line < SCREEN_H && line >= rendered_lines {
                        self.board.render_scanlines(rendered_lines, line + 1);
                        rendered_lines = line + 1;
                    }
                }
                cur = target;
            }
        }

        if render_video && rendered_lines < SCREEN_H {
            self.board.render_scanlines(rendered_lines, SCREEN_H);
        }

        if render_audio {
            self.board.audio_frac_accum +=
                u64::from(self.audio_mixer.sample_rate()) * CYCLES_PER_FRAME;
            let out_frames = (self.board.audio_frac_accum / CPU_CLOCK_HZ) as usize;
            self.board.audio_frac_accum %= CPU_CLOCK_HZ;

            self.audio_mixer.begin_frame(out_frames);
            // MAME segas24.cpp routes the YM2151 at 0.5 and the DAC at 0.5; forge-ym2151 sums its
            // channels at a quarter of the operator scale, so the YM2151 takes 4 x 0.5.
            self.audio_mixer.mix_resampled_stereo(&self.board.ym_buf, 512);
            self.audio_mixer.mix_resampled_mono(&self.board.dac_buf, 256);
            self.audio_mixer.finish_frame(false);
        } else {
            self.audio_mixer.begin_frame(0);
            self.audio_mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.board.reset_hw();
        self.started = false;
        self.audio_mixer.reset();

        self.main_cpu = M68kCpu::new();
        {
            let mut bus = CpuBus {
                board: &mut self.board,
                is_sub: false,
                time_base: 0,
                time_limit: 0,
                slow_sub: false,
            };
            self.main_cpu.reset(&mut bus);
        }
        self.sub_cpu = M68kCpu::new();
        self.sub_cpu.set_cycles(self.main_cpu.cycles());
        self.board.board_cycle = self.main_cpu.cycles();
        self.board.ym_next_cycle = self.board.board_cycle + YM_CYCLES_PER_SAMPLE;
        self.board.next_frc_cycle = self.board.board_cycle + FRC_DIV_MODE1;
        self.board.frc_base_cycle = self.board.board_cycle;
        self.board.irq_synctime = self.board.board_cycle;
        self.board.irq_vsynctime = self.board.board_cycle;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.board.rgba_buf }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.board.config = *config;
    }

    fn fast_boot_frames(&self) -> usize {
        if self.board.profile.track_size > 0 { 750 } else { 450 }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SS24", 1, |io, _| {
            self.main_cpu.state(io);
            self.sub_cpu.state(io);
            if let Some(fd) = &mut self.board.sub_fd1094 {
                fd.state(io);
            }
            self.board.sub_ram.state(io);
            self.board.share_ram.state(io);
            self.board.tile_ram.state(io);
            self.board.char_ram.state(io);
            self.board.sprite_ram.state(io);
            self.board.palette_ram.state(io);
            self.board.mixer_regs.state(io);

            self.board.io_5296.state(io);
            self.board.ym2151.state(io);
            self.audio_mixer.state(io);
            self.board.ym_reset_n.state(io);
            self.board.dac_val.state(io);
            self.board.dac_active.state(io);
            self.board.dac_prev_in.state(io);
            self.board.dac_prev_out.state(io);

            // Persist writable track 0 NVRAM and any extra floppy writes deterministically.
            self.board.floppy_extra_written.state(io);
            let nv_len = (2 * self.board.profile.track_size).min(self.board.floppy_ram.len());
            if nv_len > 0 {
                io.bytes(&mut self.board.floppy_ram[..nv_len]);
            }
            if self.board.floppy_extra_written && self.board.floppy_ram.len() > nv_len {
                io.bytes(&mut self.board.floppy_ram[nv_len..]);
            } else if io.loading() && self.board.floppy_ram.len() > nv_len {
                self.board.floppy_ram[nv_len..].copy_from_slice(&self.board.floppy_orig[nv_len..]);
            }

            self.board.fdc_track_side.state(io);
            self.board.fdc_mode.state(io);
            self.board.fdc_status.state(io);
            self.board.fdc_track.state(io);
            self.board.fdc_sector.state(io);
            self.board.fdc_data.state(io);
            self.board.fdc_phys_track.state(io);
            self.board.fdc_irq.state(io);
            self.board.fdc_drq.state(io);
            self.board.fdc_span.state(io);
            self.board.fdc_pos.state(io);
            self.board.fdc_index_count.state(io);

            self.board.curbank.state(io);
            self.board.mlatch.state(io);
            self.board.frc_mode.state(io);
            self.board.frc_base_cycle.state(io);
            self.board.next_frc_cycle.state(io);
            self.board.irq_frc_line.state(io);

            self.board.irq_tdata.state(io);
            self.board.irq_tval.state(io);
            self.board.irq_tmode.state(io);
            self.board.irq_allow.state(io);
            self.board.irq_timer_pend.state(io);
            self.board.irq_yms.state(io);
            self.board.irq_vblank.state(io);
            self.board.irq_sprite.state(io);
            self.board.irq_synctime.state(io);
            self.board.irq_vsynctime.state(io);
            self.board.next_timer_fire_cycle.state(io);

            self.board.cnt1.state(io);
            self.board.sub_halted.state(io);
            self.board.pending_sub_reset.state(io);
            self.board.board_cycle.state(io);
            self.board.ym_next_cycle.state(io);
            self.board.audio_frac_accum.state(io);
            self.board.gground_slow_until.state(io);
            self.board.gground_sub_rem.state(io);

            self.board.cur_input_line.state(io);
            self.board.upd[0].state(io);
            self.board.upd[1].state(io);
            self.board.adc[0].state(io);
            self.board.adc[1].state(io);
            self.board.paddle_pos.state(io);

            if io.loading() {
                self.board.rebuild_palette();
                self.board.irq_dirty = true;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        let len = 2 * self.board.profile.track_size;
        if len > 0 && self.board.floppy_ram.len() >= len {
            Some(&self.board.floppy_ram[..len])
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let len = (2 * self.board.profile.track_size).min(self.board.floppy_ram.len());
        let copy_n = len.min(data.len());
        if copy_n > 0 {
            self.board.floppy_ram[..copy_n].copy_from_slice(&data[..copy_n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.share_ram)
    }
}

/// Creates a Sega System 24 board driver.
pub fn create_s24(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SegaS24Driver::new(rom_set, config)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cab_rom::{Orientation, RomRegionDesc, ScreenSpec};

    static TEST_S24_DESC: RomSetDesc = RomSetDesc {
        shortname: "s24test",
        parent: None,
        bios: None,
        description: "Synthetic System 24 Test Set",
        year: "1990",
        manufacturer: "Sega",
        driver_id: "sega_s24",
        screen: ScreenSpec {
            width: 496,
            height: 384,
            refresh_hz: 57.52416,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 3,
        uses_pointer: false,
        uses_analog: false,
        regions: &[] as &[RomRegionDesc],
    };

    fn make_synthetic_board(profile: S24Profile) -> S24Board {
        let mut floppy = vec![0u8; profile.track_size * 4];
        for (i, b) in floppy.iter_mut().enumerate() {
            *b = (i.wrapping_mul(17) ^ (i >> 8)) as u8;
        }
        let romboard = if profile.has_romboard { vec![0xA5; ROMBOARD_SIZE] } else { Vec::new() };
        S24Board::new(
            profile,
            DriverConfig::default(),
            vec![0; MAIN_ROM_SIZE],
            romboard,
            floppy,
            None,
        )
    }

    #[test]
    fn palette_315_5242_normal_shadow_and_highlight() {
        // Pure max white without bit 15 -> normal (255,255,255), shadow (153,153,153).
        let (norm, shad) = decode_s24_palette_entry(0x7FFF);
        assert_eq!(norm, [255, 255, 255, 255]);
        assert_eq!(shad, [153, 153, 153, 255]);

        // Pure black with bit 15 -> normal (0,0,0), highlight (102,102,102).
        let (norm_b, hi_b) = decode_s24_palette_entry(0x8000);
        assert_eq!(norm_b, [0, 0, 0, 255]);
        assert_eq!(hi_b, [102, 102, 102, 255]);
    }

    #[test]
    fn magic_latch_permutation_and_reset() {
        let profile = select_profile("bnzabros", true, true);
        let mut board = make_synthetic_board(profile);
        assert_eq!(board.mlatch, 0);

        board.mlatch_w(0x01);
        assert_eq!(board.mlatch, 0x01);
        // Bit 0 maps to MLT_BNZABROS[0] = 2 -> mxor = 0x04; 0x00 ^ 0x04 = 0x04.
        board.mlatch_w(0x00);
        assert_eq!(board.mlatch, 0x04);
        // Writing 0xFF resets the latch to 0x00.
        board.mlatch_w(0xFF);
        assert_eq!(board.mlatch, 0x00);
    }

    #[test]
    fn fdc_seek_read_and_write_roundtrip() {
        let profile = select_profile("bnzabros", true, true);
        let mut board = make_synthetic_board(profile);

        // Restore to track 0.
        board.fdc_w(0, 0x00, 0x00FF);
        assert_eq!(board.fdc_r(0), 4);
        assert_eq!(board.fdc_r(1), 0);

        // Seek to track 1.
        board.fdc_w(3, 0x01, 0x00FF);
        board.fdc_w(0, 0x10, 0x00FF);
        assert_eq!(board.fdc_r(1), 1);

        // Read Multiple on track 1, side 0.
        board.fdc_w(0, 0x90, 0x00FF);
        assert_ne!(board.fdc_status_r() & 1, 0); // DRQ asserted
        let base = 2 * profile.track_size;
        assert_eq!(board.fdc_r(3) as u8, board.floppy_orig[base]);
        assert_eq!(board.fdc_r(3) as u8, board.floppy_orig[base + 1]);

        // Forced interrupt cancels DRQ.
        board.fdc_w(0, 0xD0, 0x00FF);
        assert_eq!(board.fdc_status_r() & 1, 0);

        // Write Multiple to track 0, side 0.
        board.fdc_w(0, 0x00, 0x00FF);
        board.fdc_w(0, 0xB0, 0x00FF);
        board.fdc_w(3, 0x42, 0x00FF);
        board.fdc_w(3, 0x99, 0x00FF);
        assert_eq!(board.floppy_ram[0], 0x42);
        assert_eq!(board.floppy_ram[1], 0x99);
    }

    #[test]
    fn irq_timer_hsync_and_frc_modes() {
        let profile = select_profile("bnzabros", true, true);
        let mut board = make_synthetic_board(profile);

        // Configure 12-bit timer in HSYNC mode (mode 1) starting from 0xFFE (overflow after 2 lines).
        board.irq_w(0, 0x0FFE, 0xFFFF, 0);
        board.irq_tval = 0x0FFE;
        board.irq_w(1, 0x0001, 0x00FF, 0);
        board.irq_w(2, 1 << IRQ_TIMER, 0xFFFF, 0);
        assert_eq!(board.effective_ipl(false), 0);

        board.catch_up_peripherals(CYCLES_PER_LINE * 2);
        assert!(board.irq_timer_pend[0]);
        assert_eq!(board.effective_ipl(false), IRQ_TIMER + 1);

        // Reading offset 2 acknowledges timer IRQ for main CPU.
        let _ = board.irq_r(2, CYCLES_PER_LINE * 2);
        assert_eq!(board.effective_ipl(false), 0);

        // FRC mode 0 ticks every 24 cycles mod 256; mode 1 ticks every 1536 cycles mod 0x67.
        board.frc_mode_w(0, 0);
        assert_eq!(board.frc_r(24 * 10), 10);
        board.frc_mode_w(1, 100);
        assert_eq!(board.frc_r(100 + 1536 * 5), 5);
    }

    #[test]
    fn segaic24_tilemap_sprite_priority_and_shadow() {
        let profile = select_profile("bnzabros", true, true);
        let mut board = make_synthetic_board(profile);

        // Palette 0 color 0 = blue (backdrop), color 1 = green (tile), sprite color 2 (0x1002) = red.
        board.write_palette_word(0x0000, 0x4F00, 0xFFFF); // bright blue
        board.write_palette_word(0x0001, 0x20F0, 0xFFFF); // bright green
        board.write_palette_word(0x1002, 0x100F, 0xFFFF); // bright red

        // Tile 1: solid pen 1 (8x8).
        for row in 0..8 {
            board.char_ram[16 + row * 2] = 0x1111;
            board.char_ram[16 + row * 2 + 1] = 0x1111;
        }
        // Place tile 1 on layer 0 at (0, 0), low priority (cat 0).
        board.tile_ram[0] = 0x0001;
        // Disable layers 1, 2, 3.
        board.tile_ram[0x5005] = 0x8000;
        board.tile_ram[0x5006] = 0x8000;
        board.tile_ram[0x5007] = 0x8000;

        // Mixer: layers 0..7 at pri 1, sprites 8..11 at pri 2 (above tilemap).
        board.mixer_regs[0..8].fill(1);
        board.mixer_regs[8..12].fill(2);

        // Sprite 0 at (x=8 -> screen 0, y=0), 1x1 tile (8x8), sprite tile 16 (offset 0x100),
        // color table at entry 0x10 (word 0x80): pen 1 -> color 2 (red), pen 2 -> color 1 (shadow).
        board.sprite_ram[0] = 0x0001; // normal sprite, next = 1
        board.sprite_ram[1] = 0x3F3F; // 1:1 zoom
        board.sprite_ram[2] = 0x0010; // sprite tile 16 -> offset 0x100
        board.sprite_ram[3] = 0x0010; // indirect palette at word 0x80
        board.sprite_ram[4] = 0x0000; // y = 0, sy = 1
        board.sprite_ram[5] = 0x0008; // x = 8 -> screen x = 0, sx = 1
        // Entry 1: end of sprite list.
        board.sprite_ram[8] = 0xC000;

        // Indirect color table at 0x80: pen 0=0 (trans), pen 1=2 (red), pen 2=1 (shadow).
        board.sprite_ram[0x80] = 0x0002;
        board.sprite_ram[0x81] = 0x0100;

        // Sprite tile data at 0x100: row 0 pixels [1, 2, 0, 0, 0, 0, 0, 0].
        board.sprite_ram[0x100] = 0x1200;

        board.render_scanlines(0, 8);
        // Pixel (0, 0): sprite pen 1 -> red (255, 0, 0, 255).
        assert_eq!(&board.rgba_buf[0..4], &[255, 0, 0, 255]);
        // Pixel (1, 0): sprite pen 2 -> shadow over green tile -> (0, 153, 0, 255).
        assert_eq!(&board.rgba_buf[4..8], &[0, 153, 0, 255]);
        // Pixel (2, 0): sprite pen 0 (transparent) -> green tile (0, 255, 0, 255).
        assert_eq!(&board.rgba_buf[8..12], &[0, 255, 0, 255]);
        // Pixel (8, 0): tile 0 (pen 0) -> backdrop blue (0, 0, 255, 255).
        assert_eq!(&board.rgba_buf[32..36], &[0, 0, 255, 255]);
    }

    #[test]
    fn synthetic_dual_cpu_boot_audio_and_savestate_determinism() {
        // Build a minimal 68000 BIOS ROM that:
        // 1. Sets palette 0 color 0 to bright cyan, writes tile 1 to layer 0.
        // 2. Configures 315-5296 Port H as output, releases YM2151 reset & sub-CPU reset (cnt = 0x06),
        //    writes a sub-CPU loop into 0xF00000 that increments 0x080000 (share RAM),
        //    and toggles Port H DAC in a loop.
        let mut rom = vec![0u8; MAIN_ROM_SIZE];
        let emit_be32 = |buf: &mut [u8], addr: usize, val: u32| {
            buf[addr..addr + 4].copy_from_slice(&val.to_be_bytes());
        };
        let emit_be16 = |buf: &mut [u8], addr: usize, val: u16| {
            buf[addr..addr + 2].copy_from_slice(&val.to_be_bytes());
        };

        // Reset vectors: SSP = 0x080400, PC = 0x000100.
        emit_be32(&mut rom, 0x0000, 0x0008_0400);
        emit_be32(&mut rom, 0x0004, 0x0000_0100);

        let mut pc = 0x0100usize;
        // Write sub-CPU reset vectors at 0xF00000: SSP = 0x000400, PC = 0x000010.
        // MOVE.L #$00000400, $00F00000.L
        emit_be16(&mut rom, pc, 0x23FC);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0000_0400);
        pc += 4;
        emit_be32(&mut rom, pc, 0x00F0_0000);
        pc += 4;
        // MOVE.L #$00000010, $00F00004.L
        emit_be16(&mut rom, pc, 0x23FC);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0000_0010);
        pc += 4;
        emit_be32(&mut rom, pc, 0x00F0_0004);
        pc += 4;
        // Sub-CPU code at 0xF00010: ADDQ.W #1, $00080000.L (0x5279 0008 0000); BRA.S -8 (0x60F8)
        emit_be16(&mut rom, pc, 0x23FC);
        pc += 2;
        emit_be32(&mut rom, pc, 0x5279_0008);
        pc += 4;
        emit_be32(&mut rom, pc, 0x00F0_0010);
        pc += 4;
        emit_be16(&mut rom, pc, 0x23FC);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0000_60F8);
        pc += 4;
        emit_be32(&mut rom, pc, 0x00F0_0014);
        pc += 4;

        // Write palette 0 = 0x7FF0 (bright cyan).
        // MOVE.W #$7FF0, $00400000.L
        emit_be16(&mut rom, pc, 0x33FC);
        pc += 2;
        emit_be16(&mut rom, pc, 0x7FF0);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0040_0000);
        pc += 4;

        // 315-5296 dir (reg 0x0F -> 0x80001F) = 0x80 (Port H output).
        emit_be16(&mut rom, pc, 0x13FC);
        pc += 2;
        emit_be16(&mut rom, pc, 0x0080);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0080_001F);
        pc += 4;

        // 315-5296 cnt (reg 0x0E -> 0x80001D) = 0x06 (cnt1=1 unhalt subcpu, cnt2=1 release YM2151).
        emit_be16(&mut rom, pc, 0x13FC);
        pc += 2;
        emit_be16(&mut rom, pc, 0x0006);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0080_001D);
        pc += 4;

        // Main loop: write Port H DAC alternating 0xFF and 0x00.
        let loop_pc = pc;
        emit_be16(&mut rom, pc, 0x13FC);
        pc += 2;
        emit_be16(&mut rom, pc, 0x00FF);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0080_000F);
        pc += 4;
        emit_be16(&mut rom, pc, 0x13FC);
        pc += 2;
        emit_be16(&mut rom, pc, 0x0000);
        pc += 2;
        emit_be32(&mut rom, pc, 0x0080_000F);
        pc += 4;
        let disp = (loop_pc as isize - (pc as isize + 2)) as i8 as u8;
        emit_be16(&mut rom, pc, 0x6000 | u16::from(disp));

        let mut drv = SegaS24Driver::from_parts(
            &TEST_S24_DESC,
            &DriverConfig::default(),
            rom,
            Vec::new(),
            Vec::new(),
            None,
        );
        let input = FrameInput::default();
        drv.step_frame(&input, true, true);

        // Verify sub-CPU ran and incremented share_ram[0..2].
        let ram = drv.system_ram().expect("system_ram");
        let counter = u16::from_be_bytes([ram[0], ram[1]]);
        assert!(counter > 0, "sub-CPU should have incremented shared RAM counter");

        // Verify non-blank video and non-silent audio.
        let vf = drv.video_frame();
        assert_eq!((vf.width, vf.height), (496, 384));
        assert!(vf.rgba.as_chunks::<4>().0.iter().any(|px| px[1] > 200 && px[2] > 200));
        assert!(!drv.audio_samples().is_empty());
        assert!(drv.audio_samples().iter().any(|&s| s != 0));

        // Verify deterministic savestate round-trip.
        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let snap = save_io.into_bytes();

        drv.step_frame(&input, true, true);
        let frame_a = drv.video_frame().rgba.to_vec();
        let audio_a = drv.audio_samples().to_vec();

        let mut load_io = StateIo::load(snap);
        drv.state(&mut load_io);
        assert!(load_io.failed().is_none(), "savestate load failed: {:?}", load_io.failed());

        drv.step_frame(&input, true, true);
        assert_eq!(drv.video_frame().rgba, frame_a.as_slice());
        assert_eq!(drv.audio_samples(), audio_a.as_slice());
    }

    #[test]
    fn fdc_index_pulse_cadence_and_service_coin_start_ym2151() {
        let profile = select_profile("bnzabros", true, true);
        let mut drv = SegaS24Driver::from_parts(
            &TEST_S24_DESC,
            &DriverConfig::default(),
            vec![0; MAIN_ROM_SIZE],
            vec![0; ROMBOARD_SIZE],
            vec![0; profile.track_size * 4],
            None,
        );
        drv.board.profile = profile;

        // Verify 315-5296 Port E (SERVICE) active-low Coin/Start wiring and Port G (DSW) default.
        let mut inp = FrameInput::default();
        assert_eq!(drv.board.read_io_port_in(4), 0xFF);
        assert_eq!(drv.board.read_io_port_in(6), 0xFE); // bnzabros Demo Sounds ON (bit 0 = 0)
        inp.pads[0].0 |= ArcadePad::COIN | ArcadePad::START;
        drv.board.update_frame_inputs(&inp);
        assert_eq!(drv.board.read_io_port_in(4), 0xEE);

        // Verify FDC index pulse (status bit 5 = 0) fires once every FDC_INDEX_FRAMES frames.
        let mut pulse_frames = Vec::new();
        let blank = FrameInput::default();
        for f in 0..(usize::from(FDC_INDEX_FRAMES) * 2) {
            drv.step_frame(&blank, false, false);
            if (drv.board.fdc_status_r() & 0x20) == 0 {
                pulse_frames.push(f);
            }
        }
        // The count is 0 from power on and steps at each VBLANK, which starts a frame from the
        // second on: a pulse in the first frame, then every FDC_INDEX_FRAMES.
        assert_eq!(pulse_frames, vec![0, usize::from(FDC_INDEX_FRAMES)]);

        // Verify CNT2 (bit 2 of 315-5296 reg 0x0E) releases YM2151 reset and produces FM audio.
        drv.board.write_byte_io(0x80_001D, 0x04, drv.board.board_cycle);
        assert!(drv.board.ym_reset_n);
        let ym_writes: [(u8, u8); 10] = [
            (0x20, 0xC7), // ch0 RL=both, alg=7 (all 4 ops carriers)
            (0x28, 0x4A), // ch0 KC
            (0x40, 0x01), // M1 MUL=1
            (0x60, 0x00), // M1 TL=0 (max volume)
            (0x80, 0x1F), // M1 AR=31 (instant attack)
            (0xA0, 0x00), // M1 D1R=0
            (0xC0, 0x00), // M1 D2R=0
            (0xE0, 0x0F), // M1 D1L=0, RR=15
            (0x08, 0x00), // key off ch0
            (0x08, 0x08), // key on ch0 M1
        ];
        for (reg, val) in ym_writes {
            drv.board.write_byte_io(0x80_0101, reg, drv.board.board_cycle);
            drv.board.write_byte_io(0x80_0103, val, drv.board.board_cycle);
        }
        drv.step_frame(&blank, false, true);
        let peak = drv.audio_samples().iter().map(|s| s.unsigned_abs()).max().unwrap_or(0);
        assert!(peak > 0, "expected active YM2151 FM audio after releasing CNT2 reset");
    }
}
