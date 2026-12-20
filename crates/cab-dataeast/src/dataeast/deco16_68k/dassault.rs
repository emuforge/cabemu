//! Data East Thunder Zone / Desert Assault (`dassault.cpp`, PCBs DE-0344-3 + DE-0345-1)
//! dual-68000 arcade driver.
//!
//! Supports all 6 sets: `thndzone`, `thndzonea`, `thndzone4`, `thndzonej`, `dassault`,
//! and `dassault4`.
//!
//! Hardware:
//! - Main CPU: Data East 59 (Motorola 68000) @ 14 MHz
//! - Sub CPU: Data East 59 (Motorola 68000) @ 14 MHz
//! - Shared RAM: Fujitsu MB8421 / MB8431 2Kx16 dual-port SRAM with mailbox interrupts
//!   (Main IPL 5, Sub IPL 6)
//! - Sound CPU: Data East 45 (HuC6280) @ 4.0275 MHz
//! - Sound chips: YM2203 @ 4.0275 MHz, YM2151 @ 3.58 MHz (CT1 switches OKI2 bank),
//!   2x OKI MSM6295 @ 1.0068 / 2.01375 MHz
//! - Video: Dual DECO 55 tilemap generators (`Deco16Ic`), dual DECO 52 sprite generators
//!   (`DecoSpr`) with alpha-blended sprite layer 2, 4096-entry 24-bit xBGR888 palette
//!
//! Derived from audited MAME `mame0289` (`src/mame/dataeast/dassault.cpp` and
//! `src/devices/machine/mb8421.h`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Palette};
use forge_huc6280::{Bus as HucBus, Huc6280, irq as huc_irq};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;

use crate::dataeast::shared::deco_audio::{Commands, SLICES, deco_oki};
use crate::dataeast::shared::{
    Deco16Ic, Deco16Size, DecoScreen, DecoSpr, DecodedGfx, DrawFlags, alpha_blend_rgba,
    deco_audio::oki_bank_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    Deco16Palette, cycles_per_frame, optional_region, read_rom_u8, read_rom_u16, read_word_ram,
    read_word_ram_u8, require_region, stereo_frames_per_video_frame, write_word_ram,
    write_word_ram_u8,
};

/// Registered driver ID for the Thunder Zone / Desert Assault board family.
pub const DRIVER_ID: &str = "deco_dassault";

/// Human-readable hardware family name.
pub const FAMILY_NAME: &str = "Data East Thunder Zone / Desert Assault";

const SCREEN_W: u32 = 320;
const SCREEN_H: u32 = 240;
const VIS_Y_TOP: i32 = 8;
const REFRESH_HZ: f64 = 7_000_000.0 / (442.0 * 274.0);
const CPU_CLOCK_HZ: u32 = 14_000_000;
const SCANLINES_PER_FRAME: u32 = 274;
const VBLANK_START_LINE: u32 = 248;
const SUB_SLICES_PER_LINE: u32 = 8;

const HUC_CLOCK_HZ: u32 = 32_220_000 / 8;
const YM2203_CLOCK_HZ: u32 = 32_220_000 / 8;
const YM2151_CLOCK_HZ: u32 = 32_220_000 / 9;
const OKI1_CLOCK_HZ: u32 = 32_220_000 / 32;
const OKI2_CLOCK_HZ: u32 = 32_220_000 / 16;

/// Decodes planar ROM tiles with an explicit tile count (avoids fractional plane ambiguity).
#[allow(clippy::too_many_arguments)]
fn decode_planar_exact(
    rom: &[u8],
    width: usize,
    height: usize,
    count: usize,
    plane_offsets: &[usize],
    x_offsets: &[usize],
    y_offsets: &[usize],
    char_inc: usize,
) -> DecodedGfx {
    if rom.is_empty() || count == 0 || plane_offsets.is_empty() {
        return DecodedGfx { width, height, count: 0, pixels: Vec::new() };
    }
    let tile_pixels = width * height;
    let mut pixels = vec![0u8; count * tile_pixels];
    let planes = plane_offsets.len();

    for tile in 0..count {
        let tile_base = tile * char_inc;
        let dst_base = tile * tile_pixels;
        for (y, &yoff) in y_offsets.iter().take(height).enumerate() {
            let row_dst = dst_base + y * width;
            for (x, &xoff) in x_offsets.iter().take(width).enumerate() {
                let mut pix = 0u8;
                for (p, &poff) in plane_offsets.iter().enumerate() {
                    let bit_pos = tile_base + poff + yoff + xoff;
                    let byte_idx = bit_pos >> 3;
                    if byte_idx < rom.len() {
                        let shift = 7 - (bit_pos & 7);
                        let bit = (rom[byte_idx] >> shift) & 1;
                        pix |= bit << (planes - 1 - p);
                    }
                }
                pixels[row_dst + x] = pix;
            }
        }
    }
    DecodedGfx { width, height, count, pixels }
}

/// Decodes Desert Assault 8x8 4bpp characters (`planes = [half+8, half, 8, 0]`).
fn decode_dassault_8x8(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (16 * 8);
    let planes = [half + 8, half, 8, 0];
    let xoff = [0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112];
    decode_planar_exact(rom, 8, 8, count, &planes, &xoff, &yoff, 16 * 8)
}

/// Decodes Desert Assault 16x16 4bpp tiles and sprites (`planes = [half+8, half, 8, 0]`).
fn decode_dassault_16x16(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() * 8) / 2;
    let count = half / (64 * 8);
    let planes = [half + 8, half, 8, 0];
    let xoff = [256, 257, 258, 259, 260, 261, 262, 263, 0, 1, 2, 3, 4, 5, 6, 7];
    let yoff = [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    decode_planar_exact(rom, 16, 16, count, &planes, &xoff, &yoff, 64 * 8)
}

/// Dedicated HuC6280 sound board for Desert Assault with immediate YM2151 CT1 -> OKI2 banking.
struct DassaultSound {
    cpu: Huc6280,
    rom: Vec<u8>,
    ram: Vec<u8>,
    ym2203: Ym2203,
    ym2151: Ym2151,
    oki1: Oki6295,
    oki2: Oki6295,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    oki2_bank: usize,
    soundlatch: u8,
    soundlatch_pending: bool,
    /// Commands sent while one was unread.
    waiting: Commands,
    ym2151_frac: u64,
    ym2203_frac: u64,
    oki1_frac: u64,
    oki2_frac: u64,
    ym2151_buf: Vec<i16>,
    ym2203_buf: Vec<i16>,
    oki1_buf: Vec<i16>,
    oki2_buf: Vec<i16>,
}

impl DassaultSound {
    fn new(rom: Vec<u8>, oki1_rom: Vec<u8>, oki2_rom: Vec<u8>) -> Self {
        let mut cpu = Huc6280::new();
        cpu.internal_io = true;
        let mut s = Self {
            cpu,
            rom,
            ram: vec![0u8; 0x2000],
            ym2203: Ym2203::new(),
            ym2151: Ym2151::new(),
            oki1: deco_oki(true),
            oki2: deco_oki(true),
            oki1_rom,
            oki2_rom,
            oki2_bank: 0,
            soundlatch: 0,
            soundlatch_pending: false,
            waiting: Commands::default(),
            ym2151_frac: 0,
            ym2203_frac: 0,
            oki1_frac: 0,
            oki2_frac: 0,
            ym2151_buf: Vec::with_capacity(2048),
            ym2203_buf: Vec::with_capacity(2048),
            oki1_buf: Vec::with_capacity(1024),
            oki2_buf: Vec::with_capacity(1024),
        };
        s.reset();
        s
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.ym2203.reset();
        self.ym2151.reset();
        self.oki1.reset();
        self.oki2.reset();
        self.oki2_bank = 0;
        self.soundlatch = 0;
        self.soundlatch_pending = false;
        self.ym2151_frac = 0;
        self.ym2203_frac = 0;
        self.oki1_frac = 0;
        self.oki2_frac = 0;

        let mut cpu = core::mem::take(&mut self.cpu);
        cpu.reset(self);
        self.cpu = cpu;
    }

    fn write_soundlatch(&mut self, data: u8) {
        self.waiting.send(data, &mut self.soundlatch, &mut self.soundlatch_pending);
    }

    fn step_frame(&mut self, render_audio: bool, mixer: &mut AudioMixer) {
        let slices = SLICES;
        let master_per_frame = ((f64::from(HUC_CLOCK_HZ) * 3.0) / REFRESH_HZ).round() as u32;
        let master_per_slice = (master_per_frame / slices).max(1);

        let ym2151_rate = f64::from(YM2151_CLOCK_HZ) / 64.0;
        let ym2151_q16 = ((ym2151_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let ym2203_rate =
            f64::from(YM2203_CLOCK_HZ) / f64::from(self.ym2203.clocks_per_sample().max(1));
        let ym2203_q16 = ((ym2203_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let oki1_rate = f64::from(OKI1_CLOCK_HZ) / f64::from(self.oki1.clocks_per_sample());
        let oki1_q16 = ((oki1_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        let oki2_rate = f64::from(OKI2_CLOCK_HZ) / f64::from(self.oki2.clocks_per_sample());
        let oki2_q16 = ((oki2_rate / (REFRESH_HZ * f64::from(slices))) * 65536.0) as u64;

        self.ym2151_buf.clear();
        self.ym2203_buf.clear();
        self.oki1_buf.clear();
        self.oki2_buf.clear();

        for _ in 0..slices {
            self.waiting.deliver(&mut self.soundlatch, &mut self.soundlatch_pending);
            let mut cpu = core::mem::take(&mut self.cpu);
            cpu.run_budget(self, master_per_slice);
            self.cpu = cpu;

            self.ym2151_frac += ym2151_q16;
            let n_opm = (self.ym2151_frac >> 16) as u32;
            self.ym2151_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_opm {
                    let (l, r) = self.ym2151.step_sample();
                    self.ym2151_buf.push(l);
                    self.ym2151_buf.push(r);
                }
            } else {
                self.ym2151.step_timers_only(n_opm);
            }

            self.ym2203_frac += ym2203_q16;
            let n_opn = (self.ym2203_frac >> 16) as u32;
            self.ym2203_frac &= 0xFFFF;
            if render_audio {
                for _ in 0..n_opn {
                    self.ym2203_buf.push(half(
                        self.ym2203
                            .step_sample_mixed(route(0.40, YM2203_FM), route(0.40, YM2203_SSG)),
                    ));
                }
            } else {
                self.ym2203.step_timers_only(n_opn);
            }

            self.oki1_frac += oki1_q16;
            let n_oki1 = (self.oki1_frac >> 16) as u32;
            self.oki1_frac &= 0xFFFF;
            let oki1_slice = oki_bank_slice(&self.oki1_rom, 0);
            for _ in 0..n_oki1 {
                let s = self.oki1.step_sample(oki1_slice);
                if render_audio {
                    self.oki1_buf.push(s);
                }
            }

            self.oki2_frac += oki2_q16;
            let n_oki2 = (self.oki2_frac >> 16) as u32;
            self.oki2_frac &= 0xFFFF;
            let oki2_slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
            for _ in 0..n_oki2 {
                let s = self.oki2.step_sample(oki2_slice);
                if render_audio {
                    self.oki2_buf.push(s);
                }
            }
        }

        self.waiting.finish(&mut self.soundlatch, &mut self.soundlatch_pending);

        if render_audio {
            if !self.ym2151_buf.is_empty() {
                mixer.mix_resampled_stereo(&self.ym2151_buf, route(0.45, YM2151));
            }
            if !self.ym2203_buf.is_empty() {
                mixer.mix_resampled_mono(&self.ym2203_buf, DOUBLE);
            }
            if !self.oki1_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki1_buf, route(0.50, MSM6295));
            }
            if !self.oki2_buf.is_empty() {
                mixer.mix_resampled_mono(&self.oki2_buf, route(0.25, MSM6295));
            }
        }
    }
}

impl HucBus for DassaultSound {
    fn read(&mut self, phys: u32) -> u8 {
        if phys < 0x10_0000 {
            return if self.rom.is_empty() {
                0xFF
            } else {
                self.rom[(phys as usize) % self.rom.len()]
            };
        }
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            return self.ram[(phys - 0x1F_0000) as usize];
        }
        match phys & !0xFF {
            0x10_0000 => self.ym2203.read_port((phys & 1) as u8),
            0x11_0000 => self.ym2151.read_port((phys & 1) as u8),
            0x12_0000 => self.oki1.read_status(),
            0x13_0000 => self.oki2.read_status(),
            0x14_0000 => {
                self.soundlatch_pending = false;
                self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, phys: u32, val: u8) {
        if (0x1F_0000..0x1F_2000).contains(&phys) {
            self.ram[(phys - 0x1F_0000) as usize] = val;
            return;
        }
        match phys & !0xFF {
            0x10_0000 => self.ym2203.write_port((phys & 1) as u8, val),
            0x11_0000 => {
                self.ym2151.write_port((phys & 1) as u8, val);
                self.oki2_bank = usize::from(self.ym2151.ct1());
            }
            0x12_0000 => {
                let slice = oki_bank_slice(&self.oki1_rom, 0);
                self.oki1.write(val, slice);
            }
            0x13_0000 => {
                let slice = oki_bank_slice(&self.oki2_rom, self.oki2_bank);
                self.oki2.write(val, slice);
            }
            _ => {}
        }
    }

    fn irq_lines(&self) -> u8 {
        let mut lines = 0u8;
        if self.soundlatch_pending {
            lines |= huc_irq::IRQ1;
        }
        if self.ym2151.irq() {
            lines |= huc_irq::IRQ2;
        }
        lines
    }
}

impl Stateful for DassaultSound {
    fn state(&mut self, io: &mut StateIo) {
        self.cpu.state(io);
        self.ram.state(io);
        self.ym2203.state(io);
        self.ym2151.state(io);
        self.oki1.state(io);
        self.oki2.state(io);
        let mut bank = self.oki2_bank as u32;
        bank.state(io);
        self.oki2_bank = bank as usize;
        self.soundlatch.state(io);
        self.soundlatch_pending.state(io);
        self.ym2151_frac.state(io);
        self.ym2203_frac.state(io);
        self.oki1_frac.state(io);
        self.oki2_frac.state(io);
    }
}

/// MB8421 / MB8431 2Kx16 dual-port SRAM with left/right mailbox interrupts.
struct Mb8421DualPort {
    ram: Vec<u16>,
    intl: bool,
    intr: bool,
}

impl Mb8421DualPort {
    const INT_ADDR_LEFT: usize = 0x7FE;
    const INT_ADDR_RIGHT: usize = 0x7FF;

    fn new() -> Self {
        Self { ram: vec![0u16; 0x800], intl: false, intr: false }
    }

    fn reset(&mut self) {
        self.ram.fill(0);
        self.intl = false;
        self.intr = false;
    }

    fn left_r(&mut self, word_offset: usize) -> u16 {
        let off = word_offset & 0x7FF;
        if off == Self::INT_ADDR_LEFT {
            self.intl = false;
        }
        self.ram[off]
    }

    fn left_w(&mut self, word_offset: usize, val: u16, mem_mask: u16) {
        let off = word_offset & 0x7FF;
        self.ram[off] = (self.ram[off] & !mem_mask) | (val & mem_mask);
        if off == Self::INT_ADDR_RIGHT {
            self.intr = true;
        }
    }

    fn right_r(&mut self, word_offset: usize) -> u16 {
        let off = word_offset & 0x7FF;
        if off == Self::INT_ADDR_RIGHT {
            self.intr = false;
        }
        self.ram[off]
    }

    fn right_w(&mut self, word_offset: usize, val: u16, mem_mask: u16) {
        let off = word_offset & 0x7FF;
        self.ram[off] = (self.ram[off] & !mem_mask) | (val & mem_mask);
        if off == Self::INT_ADDR_LEFT {
            self.intl = true;
        }
    }
}

impl Stateful for Mb8421DualPort {
    fn state(&mut self, io: &mut StateIo) {
        self.ram.state(io);
        self.intl.state(io);
        self.intr.state(io);
    }
}

struct DassaultBoard {
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    main_ram: Vec<u8>,
    sub_ram: Vec<u8>,
    shared: Mb8421DualPort,
    tilegen: [Deco16Ic; 2],
    rowscroll_2: Vec<u16>,
    rowscroll_4: Vec<u16>,
    // spriteram[0] = Sub CPU (spriteram1), spriteram[1] = Main CPU (spriteram2)
    spriteram: [Vec<u16>; 2],
    spriteram_buf: [Vec<u16>; 2],
    sprgen: [DecoSpr; 2],
    palette: Deco16Palette,
    sound: DassaultSound,
    priority: u16,
    main_vbl_irq: bool,
    sub_vbl_irq: bool,
    in_vblank: bool,
    p1_p2: u16,
    p3_p4: u16,
    dsw1: u8,
    dsw2: u8,
    system: u8,
    is_4p_only: bool,
    is_us_selectable: bool,
    frame_count: u64,
}

impl DassaultBoard {
    #[allow(clippy::too_many_arguments)]
    fn new(
        shortname: &str,
        main_rom: Vec<u8>,
        sub_rom: Vec<u8>,
        audio_rom: Vec<u8>,
        oki1_rom: Vec<u8>,
        oki2_rom: Vec<u8>,
        config: &DriverConfig,
    ) -> Self {
        let is_4p_only = matches!(shortname, "thndzone4" | "dassault4");
        let is_us_selectable = shortname == "dassault";
        let mut board = Self {
            main_rom,
            sub_rom,
            main_ram: vec![0u8; 0x4000],
            sub_ram: vec![0u8; 0x4000],
            shared: Mb8421DualPort::new(),
            tilegen: [
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0, 16),
                Deco16Ic::new(Deco16Size::Size64x32, Deco16Size::Size64x32, 0, 16),
            ],
            rowscroll_2: vec![0u16; 0x800],
            rowscroll_4: vec![0u16; 0x800],
            spriteram: [vec![0u16; 0x800], vec![0u16; 0x800]],
            spriteram_buf: [vec![0u16; 0x800], vec![0u16; 0x800]],
            sprgen: [DecoSpr::new(), DecoSpr::new()],
            palette: Deco16Palette::new(4096),
            sound: DassaultSound::new(audio_rom, oki1_rom, oki2_rom),
            priority: 0,
            main_vbl_irq: false,
            sub_vbl_irq: false,
            in_vblank: false,
            p1_p2: 0xFFFF,
            p3_p4: 0xFFFF,
            dsw1: 0xFF,
            dsw2: 0x7F,
            system: 0xF7,
            is_4p_only,
            is_us_selectable,
            frame_count: 0,
        };
        board.apply_config(config);
        board
    }

    fn reset(&mut self) {
        self.main_ram.fill(0);
        self.sub_ram.fill(0);
        self.shared.reset();
        self.tilegen[0].reset();
        self.tilegen[1].reset();
        self.rowscroll_2.fill(0);
        self.rowscroll_4.fill(0);
        self.spriteram[0].fill(0);
        self.spriteram[1].fill(0);
        self.spriteram_buf[0].fill(0);
        self.spriteram_buf[1].fill(0);
        self.sprgen[0].reset();
        self.sprgen[1].reset();
        self.palette.reset();
        self.sound.reset();
        self.priority = 0;
        self.main_vbl_irq = false;
        self.sub_vbl_irq = false;
        self.in_vblank = false;
        self.frame_count = 0;
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        // SW1: 1C/1C Coin A & B, Flip Off, 2-to-start Off.
        self.dsw1 = 0xFF;
        // SW2: Normal difficulty (0x0C), Max Players = 2 (0x20 / 0x30), Demo Sounds On (bit 7 = 0).
        let mut dsw2 = 0x7Fu8;
        let diff_bits = match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x08,
            Difficulty::Default | Difficulty::Normal => 0x0C,
            Difficulty::Hard => 0x04,
            Difficulty::Hardest => 0x00,
        };
        dsw2 = (dsw2 & !0x0C) | diff_bits;
        if self.is_us_selectable {
            // Keep default 2-player selectable (0x30) unless changed.
            dsw2 |= 0x30;
        }
        self.dsw2 = dsw2;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut p12 = 0xFFFFu16;
        let p1 = input.pads[0];
        if p1.has(ArcadePad::UP) {
            p12 &= !0x0001;
        }
        if p1.has(ArcadePad::DOWN) {
            p12 &= !0x0002;
        }
        if p1.has(ArcadePad::LEFT) {
            p12 &= !0x0004;
        }
        if p1.has(ArcadePad::RIGHT) {
            p12 &= !0x0008;
        }
        if p1.has(ArcadePad::BTN1) {
            p12 &= !0x0010;
        }
        if p1.has(ArcadePad::BTN2) {
            p12 &= !0x0020;
        }
        if !self.is_4p_only && p1.has(ArcadePad::START) {
            p12 &= !0x0080;
        }

        let p2 = input.pads[1];
        if p2.has(ArcadePad::UP) {
            p12 &= !0x0100;
        }
        if p2.has(ArcadePad::DOWN) {
            p12 &= !0x0200;
        }
        if p2.has(ArcadePad::LEFT) {
            p12 &= !0x0400;
        }
        if p2.has(ArcadePad::RIGHT) {
            p12 &= !0x0800;
        }
        if p2.has(ArcadePad::BTN1) {
            p12 &= !0x1000;
        }
        if p2.has(ArcadePad::BTN2) {
            p12 &= !0x2000;
        }
        if !self.is_4p_only && p2.has(ArcadePad::START) {
            p12 &= !0x8000;
        }
        self.p1_p2 = p12;

        let mut p34 = 0xFFFFu16;
        let p3 = input.pads[2];
        if p3.has(ArcadePad::UP) {
            p34 &= !0x0001;
        }
        if p3.has(ArcadePad::DOWN) {
            p34 &= !0x0002;
        }
        if p3.has(ArcadePad::LEFT) {
            p34 &= !0x0004;
        }
        if p3.has(ArcadePad::RIGHT) {
            p34 &= !0x0008;
        }
        if p3.has(ArcadePad::BTN1) {
            p34 &= !0x0010;
        }
        if p3.has(ArcadePad::BTN2) {
            p34 &= !0x0020;
        }
        if p3.has(ArcadePad::COIN) {
            p34 &= !0x0080;
        }

        let p4 = input.pads[3];
        if p4.has(ArcadePad::UP) {
            p34 &= !0x0100;
        }
        if p4.has(ArcadePad::DOWN) {
            p34 &= !0x0200;
        }
        if p4.has(ArcadePad::LEFT) {
            p34 &= !0x0400;
        }
        if p4.has(ArcadePad::RIGHT) {
            p34 &= !0x0800;
        }
        if p4.has(ArcadePad::BTN1) {
            p34 &= !0x1000;
        }
        if p4.has(ArcadePad::BTN2) {
            p34 &= !0x2000;
        }
        if p4.has(ArcadePad::COIN) {
            p34 &= !0x8000;
        }
        self.p3_p4 = p34;

        let mut sys = 0xF7u8;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) || input.service_active {
            sys &= !0x04;
        }
        self.system = sys;
    }

    fn main_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFF => read_rom_u16(&self.main_rom, a as usize),
            0x100000..=0x103FFF => self.palette.read_32_half(((a - 0x100000) >> 1) as usize, true),
            0x1C0000..=0x1C000F => match (a - 0x1C0000) as usize {
                0 => self.p1_p2,
                2 => self.p3_p4,
                4 => u16::from(self.dsw1),
                6 => u16::from(self.dsw2),
                8 => u16::from(self.system | if self.in_vblank { 0x08 } else { 0x00 }),
                _ => 0xFFFF,
            },
            0x200000..=0x201FFF => self.tilegen[0].vram_r(0, ((a - 0x200000) >> 1) as usize),
            0x202000..=0x203FFF => self.tilegen[0].vram_r(1, ((a - 0x202000) >> 1) as usize),
            0x240000..=0x240FFF => self.tilegen[1].vram_r(0, ((a - 0x240000) >> 1) as usize),
            0x242000..=0x242FFF => self.tilegen[1].vram_r(1, ((a - 0x242000) >> 1) as usize),
            0x3F8000..=0x3FBFFF => {
                let off = (a - 0x3F8000) as usize;
                u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]])
            }
            0x3FC000..=0x3FCFFF => {
                read_word_ram(&self.spriteram[1], ((a - 0x3FC000) >> 1) as usize)
            }
            0x3FE000..=0x3FEFFF => self.shared.left_r(((a - 0x3FE000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn main_read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => read_rom_u8(&self.main_rom, a as usize),
            0x3F8000..=0x3FBFFF => self.main_ram[(a - 0x3F8000) as usize],
            0x3FC000..=0x3FCFFF => read_word_ram_u8(&self.spriteram[1], (a - 0x3FC000) as usize),
            _ => {
                let w = self.main_read_word(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
        }
    }

    fn main_write_word_masked(&mut self, addr: u32, val: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x100000..=0x103FFF => {
                self.palette.write_32_half(((a - 0x100000) >> 1) as usize, val, mem_mask, true);
            }
            0x140004 => self.main_vbl_irq = false,
            0x140006 => {}
            0x180000 => {
                if (mem_mask & 0x00FF) != 0 {
                    self.sound.write_soundlatch((val & 0xFF) as u8);
                }
            }
            0x1C000A => {
                self.priority = (self.priority & !mem_mask) | (val & mem_mask);
            }
            0x1C000C => {
                self.spriteram_buf[1].copy_from_slice(&self.spriteram[1]);
            }
            0x1C000E => {} // coin counter
            0x200000..=0x201FFF => {
                self.tilegen[0].vram_w(0, ((a - 0x200000) >> 1) as usize, val, mem_mask);
            }
            0x202000..=0x203FFF => {
                self.tilegen[0].vram_w(1, ((a - 0x202000) >> 1) as usize, val, mem_mask);
            }
            0x212000..=0x212FFF => {
                write_word_ram(
                    &mut self.rowscroll_2,
                    ((a - 0x212000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x220000..=0x22000F => {
                self.tilegen[0].control_w(((a - 0x220000) >> 1) as usize, val, mem_mask);
            }
            0x240000..=0x240FFF => {
                self.tilegen[1].vram_w(0, ((a - 0x240000) >> 1) as usize, val, mem_mask);
            }
            0x242000..=0x242FFF => {
                self.tilegen[1].vram_w(1, ((a - 0x242000) >> 1) as usize, val, mem_mask);
            }
            0x252000..=0x252FFF => {
                write_word_ram(
                    &mut self.rowscroll_4,
                    ((a - 0x252000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x260000..=0x26000F => {
                self.tilegen[1].control_w(((a - 0x260000) >> 1) as usize, val, mem_mask);
            }
            0x3F8000..=0x3FBFFF => {
                let off = (a - 0x3F8000) as usize;
                if (mem_mask & 0xFF00) != 0 {
                    self.main_ram[off] = (val >> 8) as u8;
                }
                if (mem_mask & 0x00FF) != 0 {
                    self.main_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x3FC000..=0x3FCFFF => {
                write_word_ram(
                    &mut self.spriteram[1],
                    ((a - 0x3FC000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x3FE000..=0x3FEFFF => {
                self.shared.left_w(((a - 0x3FE000) >> 1) as usize, val, mem_mask);
            }
            _ => {}
        }
    }

    fn main_write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x3F8000..=0x3FBFFF => self.main_ram[(a - 0x3F8000) as usize] = val,
            0x3FC000..=0x3FCFFF => {
                write_word_ram_u8(&mut self.spriteram[1], (a - 0x3FC000) as usize, val);
            }
            _ => {
                if (a & 1) == 0 {
                    self.main_write_word_masked(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.main_write_word_masked(a & !1, u16::from(val), 0x00FF);
                }
            }
        }
    }

    fn sub_read_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x000000..=0x07FFFF => read_rom_u16(&self.sub_rom, a as usize),
            0x100004 => {
                if self.in_vblank {
                    0x00FF
                } else {
                    0x0000
                }
            }
            0x3F8000..=0x3FBFFF => {
                let off = (a - 0x3F8000) as usize;
                u16::from_be_bytes([self.sub_ram[off], self.sub_ram[off + 1]])
            }
            0x3FC000..=0x3FCFFF => {
                read_word_ram(&self.spriteram[0], ((a - 0x3FC000) >> 1) as usize)
            }
            0x3FE000..=0x3FEFFF => self.shared.right_r(((a - 0x3FE000) >> 1) as usize),
            _ => 0xFFFF,
        }
    }

    fn sub_read_byte(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x000000..=0x07FFFF => read_rom_u8(&self.sub_rom, a as usize),
            0x3F8000..=0x3FBFFF => self.sub_ram[(a - 0x3F8000) as usize],
            0x3FC000..=0x3FCFFF => read_word_ram_u8(&self.spriteram[0], (a - 0x3FC000) as usize),
            _ => {
                let w = self.sub_read_word(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
            }
        }
    }

    fn sub_write_word_masked(&mut self, addr: u32, val: u16, mem_mask: u16) {
        let a = addr & 0x00FF_FFFE;
        match a {
            0x100000 => {
                self.spriteram_buf[0].copy_from_slice(&self.spriteram[0]);
            }
            0x100002 => {
                self.sub_vbl_irq = false;
            }
            0x100004..=0x100006 => {}
            0x3F8000..=0x3FBFFF => {
                let off = (a - 0x3F8000) as usize;
                if (mem_mask & 0xFF00) != 0 {
                    self.sub_ram[off] = (val >> 8) as u8;
                }
                if (mem_mask & 0x00FF) != 0 {
                    self.sub_ram[off + 1] = (val & 0xFF) as u8;
                }
            }
            0x3FC000..=0x3FCFFF => {
                write_word_ram(
                    &mut self.spriteram[0],
                    ((a - 0x3FC000) >> 1) as usize,
                    val,
                    mem_mask,
                );
            }
            0x3FE000..=0x3FEFFF => {
                self.shared.right_w(((a - 0x3FE000) >> 1) as usize, val, mem_mask);
            }
            _ => {}
        }
    }

    fn sub_write_byte(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x3F8000..=0x3FBFFF => self.sub_ram[(a - 0x3F8000) as usize] = val,
            0x3FC000..=0x3FCFFF => {
                write_word_ram_u8(&mut self.spriteram[0], (a - 0x3FC000) as usize, val);
            }
            _ => {
                if (a & 1) == 0 {
                    self.sub_write_word_masked(a, u16::from(val) << 8, 0xFF00);
                } else {
                    self.sub_write_word_masked(a & !1, u16::from(val), 0x00FF);
                }
            }
        }
    }

    fn main_ipl(&self) -> u8 {
        if self.shared.intl {
            5
        } else if self.main_vbl_irq {
            4
        } else {
            0
        }
    }

    fn sub_ipl(&self) -> u8 {
        if self.shared.intr {
            6
        } else if self.sub_vbl_irq {
            5
        } else {
            0
        }
    }
}

impl Stateful for DassaultBoard {
    fn state(&mut self, io: &mut StateIo) {
        self.main_ram.state(io);
        self.sub_ram.state(io);
        self.shared.state(io);
        self.tilegen[0].state(io);
        self.tilegen[1].state(io);
        self.rowscroll_2.state(io);
        self.rowscroll_4.state(io);
        self.spriteram[0].state(io);
        self.spriteram[1].state(io);
        self.spriteram_buf[0].state(io);
        self.spriteram_buf[1].state(io);
        self.sprgen[0].state(io);
        self.sprgen[1].state(io);
        self.palette.state(io);
        self.sound.state(io);
        self.priority.state(io);
        self.main_vbl_irq.state(io);
        self.sub_vbl_irq.state(io);
        self.in_vblank.state(io);
        self.frame_count.state(io);
    }
}

struct DassaultMainBus<'a>(&'a mut DassaultBoard);

impl M68kBus for DassaultMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.main_read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.main_read_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.main_write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.main_write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.main_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.main_ipl() != 0 { at } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFE;
        a == 0x140004 || (0x3FE000..=0x3FEFFF).contains(&a)
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x07FFFF || (0x3F8000..=0x3FBFFF).contains(&a)
    }
}

struct DassaultSubBus<'a>(&'a mut DassaultBoard);

impl M68kBus for DassaultSubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        self.0.sub_read_byte(addr)
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.0.sub_read_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        self.0.sub_write_byte(addr, val);
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.0.sub_write_word_masked(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.0.sub_ipl()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.0.sub_ipl() != 0 { at } else { u64::MAX }
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFE;
        a == 0x100002 || (0x3FE000..=0x3FEFFF).contains(&a)
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x07FFFF || (0x3F8000..=0x3FBFFF).contains(&a)
    }
}

/// Mixes a Desert Assault raw sprite layer onto `screen` with optional alpha blending.
#[allow(clippy::too_many_arguments)]
fn mix_dassault_layer(
    screen: &mut DecoScreen,
    palette: &Palette,
    sprite_raw: &[u16],
    pri: u16,
    primask: u16,
    penbase: usize,
    alpha: u8,
) {
    let w = screen.width() as usize;
    let h = screen.height() as usize;
    for y in 0..h {
        let row = y * w;
        for x in 0..w {
            let pix = sprite_raw[row + x];
            if (pix & primask) != pri {
                continue;
            }
            if (pix & 0x0F) != 0 {
                let mut pen = usize::from(pix & 0x1FF);
                if (pix & 0x800) != 0 {
                    pen += 0x200;
                }
                let src = palette.get(pen + penbase);
                if alpha != 0xFF && (pix & 0x600) != 0 {
                    let dst = screen.pixel_at(x as u32, y as u32);
                    screen.set_pixel(x as u32, y as u32, alpha_blend_rgba(dst, src, alpha));
                } else {
                    screen.set_pixel(x as u32, y as u32, src);
                }
            }
        }
    }
}

struct DassaultDriver {
    desc: &'static RomSetDesc,
    main_cpu: M68kCpu,
    sub_cpu: M68kCpu,
    board: DassaultBoard,
    gfx_chars: DecodedGfx,
    gfx_tiles1: DecodedGfx,
    gfx_tiles2: DecodedGfx,
    gfx_sprites1: DecodedGfx,
    gfx_sprites2: DecodedGfx,
    sprite_raw1: Vec<u16>,
    sprite_raw2: Vec<u16>,
    screen: DecoScreen,
    mixer: AudioMixer,
    cpu_speed_percent: u32,
}

impl DassaultDriver {
    fn render_video(&mut self) {
        let flip = (self.board.tilegen[0].control_r(0) & 0x0080) != 0;
        self.board.sprgen[0].flip_screen = flip;
        self.board.sprgen[1].flip_screen = flip;

        self.board.sprgen[1].draw_to_raw_bitmap(
            &mut self.sprite_raw2,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_sprites2,
            &self.board.spriteram_buf[1][..0x400],
            self.board.frame_count,
            VIS_Y_TOP,
        );
        self.board.sprgen[0].draw_to_raw_bitmap(
            &mut self.sprite_raw1,
            SCREEN_W as usize,
            SCREEN_H as usize,
            &self.gfx_sprites1,
            &self.board.spriteram_buf[0][..0x400],
            self.board.frame_count,
            VIS_Y_TOP,
        );

        let saved_ctrl0 = [self.board.tilegen[0].control[0], self.board.tilegen[1].control[0]];
        let flip_bit = if flip { 0x0080 } else { 0x0000 };
        self.board.tilegen[0].control[0] = (saved_ctrl0[0] & !0x0080) | flip_bit;
        self.board.tilegen[1].control[0] = (saved_ctrl0[1] & !0x0080) | flip_bit;

        // Effective palette bases: tiles1 = 0x00 (+0/+16), tiles2 = 0x20 (+0/+16 -> 0x20/0x30).
        self.board.tilegen[0].layers[0].colour_bank = 0x00;
        self.board.tilegen[0].layers[1].colour_bank = 0x10;
        self.board.tilegen[1].layers[0].colour_bank =
            if self.board.tilegen[1].layers[0].is_8x8() { 0x00 } else { 0x20 };
        self.board.tilegen[1].layers[1].colour_bank =
            if self.board.tilegen[1].layers[1].is_8x8() { 0x10 } else { 0x30 };

        let bank0_0 = u32::from(self.board.tilegen[0].layers[0].bankval & 0xF0) << 8;
        let bank0_1 = u32::from(self.board.tilegen[0].layers[1].bankval & 0xF0) << 8;
        let bank1_0 = u32::from(self.board.tilegen[1].layers[0].bankval & 0xF0) << 8;
        let bank1_1 = u32::from(self.board.tilegen[1].layers[1].bankval & 0xF0) << 8;

        let pal = &self.board.palette.palette;
        self.screen.clear(pal.get(3072));

        // PF4 opaque base
        self.board.tilegen[1].draw_playfield(
            1,
            &mut self.screen,
            pal,
            &self.gfx_chars,
            &self.gfx_tiles2,
            Some(&self.board.rowscroll_4),
            bank1_1,
            VIS_Y_TOP,
            DrawFlags::OPAQUE,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        match self.board.priority & 3 {
            0 => {
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0600,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles1,
                    Some(&self.board.rowscroll_2),
                    bank0_1,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0400,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles2,
                    None,
                    bank1_0,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    16,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0200,
                    0x0600,
                    0x400,
                    0xFF,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw2,
                    0x0000,
                    0x0000,
                    0x800,
                    0x80,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0000,
                    0x0600,
                    0x400,
                    0xFF,
                );
            }
            1 => {
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0600,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles2,
                    None,
                    bank1_0,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0400,
                    0x0600,
                    0x400,
                    0xFF,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw2,
                    0x0000,
                    0x0000,
                    0x800,
                    0x80,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0200,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles1,
                    Some(&self.board.rowscroll_2),
                    bank0_1,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    64,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0000,
                    0x0600,
                    0x400,
                    0xFF,
                );
            }
            3 => {
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0600,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[1].draw_playfield(
                    0,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles2,
                    None,
                    bank1_0,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    2,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0400,
                    0x0600,
                    0x400,
                    0xFF,
                );
                self.board.tilegen[0].draw_playfield(
                    1,
                    &mut self.screen,
                    pal,
                    &self.gfx_chars,
                    &self.gfx_tiles1,
                    Some(&self.board.rowscroll_2),
                    bank0_1,
                    VIS_Y_TOP,
                    DrawFlags::TRANSPARENT,
                    16,
                    0xFF,
                    |_, _, _, _| {},
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0200,
                    0x0600,
                    0x400,
                    0xFF,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw2,
                    0x0000,
                    0x0000,
                    0x800,
                    0x80,
                );
                mix_dassault_layer(
                    &mut self.screen,
                    pal,
                    &self.sprite_raw1,
                    0x0000,
                    0x0600,
                    0x400,
                    0xFF,
                );
            }
            _ => {}
        }

        // Foreground HUD (tilegen[0] layer 0)
        self.board.tilegen[0].draw_playfield(
            0,
            &mut self.screen,
            pal,
            &self.gfx_chars,
            &self.gfx_tiles1,
            None,
            bank0_0,
            VIS_Y_TOP,
            DrawFlags::TRANSPARENT,
            0,
            0xFF,
            |_, _, _, _| {},
        );

        self.board.tilegen[0].control[0] = saved_ctrl0[0];
        self.board.tilegen[1].control[0] = saved_ctrl0[1];
    }
}

impl ArcadeDriver for DassaultDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "2x M68000 @ 14 MHz + MB8421 + HuC6280 @ 4.03 MHz + YM2203 + YM2151 + 2x OKI6295 + 2x DECO55 + 2x DECO52"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.board.update_inputs(input);

        let total_cycles = cycles_per_frame(CPU_CLOCK_HZ, REFRESH_HZ, self.cpu_speed_percent);
        let main_start = self.main_cpu.cycles();
        let sub_start = self.sub_cpu.cycles();
        let total_slices = u64::from(SCANLINES_PER_FRAME * SUB_SLICES_PER_LINE);

        for line in 0..SCANLINES_PER_FRAME {
            if line == VBLANK_START_LINE {
                self.board.in_vblank = true;
                self.board.main_vbl_irq = true;
                self.board.sub_vbl_irq = true;
                self.main_cpu.invalidate_irq_cache();
                self.sub_cpu.invalidate_irq_cache();
            } else if line == VIS_Y_TOP as u32 {
                // VBLANK covers the 8 lines above the visible area too (MAME set_raw 274, 8, 248).
                self.board.in_vblank = false;
            }

            for sub_slice in 0..SUB_SLICES_PER_LINE {
                let idx = u64::from(line * SUB_SLICES_PER_LINE + sub_slice + 1);
                let delta = (total_cycles * idx) / total_slices;

                // The two 68000s step in time order: their mailbox handshakes through the
                // MB8421 lose time when one runs a slice ahead of the other.
                loop {
                    let main_at = self.main_cpu.cycles() - main_start;
                    let sub_at = self.sub_cpu.cycles() - sub_start;
                    if main_at >= delta && sub_at >= delta {
                        break;
                    }
                    let mailbox = (self.board.shared.intl, self.board.shared.intr);
                    if main_at < delta && main_at <= sub_at {
                        let mut main_bus = DassaultMainBus(&mut self.board);
                        let until = self.main_cpu.cycles() + 1;
                        crate::trace::run_m68k(&mut self.main_cpu, &mut main_bus, until, |_| true);
                    } else {
                        let mut sub_bus = DassaultSubBus(&mut self.board);
                        let until = self.sub_cpu.cycles() + 1;
                        self.sub_cpu.run(&mut sub_bus, until);
                    }
                    if mailbox != (self.board.shared.intl, self.board.shared.intr) {
                        self.main_cpu.invalidate_irq_cache();
                        self.sub_cpu.invalidate_irq_cache();
                    }
                }
            }
        }

        let stereo_frames = stereo_frames_per_video_frame(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(stereo_frames);
        }
        self.board.sound.step_frame(render_audio, &mut self.mixer);
        if render_audio {
            let _ = self.mixer.finish_frame(false);
        }

        if render_video {
            self.render_video();
        }
        self.board.frame_count = self.board.frame_count.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.reset();
        {
            let mut main_bus = DassaultMainBus(&mut self.board);
            self.main_cpu.reset(&mut main_bus);
        }
        {
            let mut sub_bus = DassaultSubBus(&mut self.board);
            self.sub_cpu.reset(&mut sub_bus);
        }
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.screen.video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        self.board.apply_config(config);
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_cpu.state(io);
        self.sub_cpu.state(io);
        self.board.state(io);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.main_ram)
    }
}

/// Instantiates a Thunder Zone / Desert Assault arcade board driver from a loaded ROM set.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let main_rom = require_region(rom_set, "maincpu")?;
    let sub_rom = require_region(rom_set, "sub")?;
    let audio_rom = require_region(rom_set, "audiocpu")?;
    let chars_rom = require_region(rom_set, "chars")?;
    let mut tiles1_rom = require_region(rom_set, "tiles1")?;
    let tiles2_rom = require_region(rom_set, "tiles2")?;
    let sprites1_rom = require_region(rom_set, "sprites1")?;
    let sprites2_rom = require_region(rom_set, "sprites2")?;
    let oki1_rom = optional_region(rom_set, "oki1");
    let oki2_rom = optional_region(rom_set, "oki2");

    // Replicate init_dassault: interleave chars into tiles1 so PF4 and PF1 share the sheet.
    if tiles1_rom.len() >= 0x120000 && chars_rom.len() >= 0x20000 {
        let tmp = tiles1_rom[0x80000..0x100000].to_vec();
        tiles1_rom[0x90000..0x110000].copy_from_slice(&tmp);
        tiles1_rom[0x80000..0x90000].copy_from_slice(&chars_rom[0x00000..0x10000]);
        tiles1_rom[0x110000..0x120000].copy_from_slice(&chars_rom[0x10000..0x20000]);
    }

    let gfx_chars = decode_dassault_8x8(&tiles1_rom);
    let gfx_tiles1 = decode_dassault_16x16(&tiles1_rom);
    let gfx_tiles2 = decode_dassault_16x16(&tiles2_rom);
    let gfx_sprites1 = decode_dassault_16x16(&sprites1_rom);
    let gfx_sprites2 = decode_dassault_16x16(&sprites2_rom);

    let mut board = DassaultBoard::new(
        rom_set.desc.shortname,
        main_rom,
        sub_rom,
        audio_rom,
        oki1_rom,
        oki2_rom,
        config,
    );
    let mut main_cpu = M68kCpu::new();
    let mut sub_cpu = M68kCpu::new();
    {
        let mut main_bus = DassaultMainBus(&mut board);
        main_cpu.reset(&mut main_bus);
    }
    {
        let mut sub_bus = DassaultSubBus(&mut board);
        sub_cpu.reset(&mut sub_bus);
    }

    Ok(Box::new(DassaultDriver {
        desc: rom_set.desc,
        main_cpu,
        sub_cpu,
        board,
        gfx_chars,
        gfx_tiles1,
        gfx_tiles2,
        gfx_sprites1,
        gfx_sprites2,
        sprite_raw1: vec![0u16; (SCREEN_W * SCREEN_H) as usize],
        sprite_raw2: vec![0u16; (SCREEN_W * SCREEN_H) as usize],
        screen: DecoScreen::new(SCREEN_W, SCREEN_H),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        cpu_speed_percent: config.cpu_speed_percent,
    }))
}
