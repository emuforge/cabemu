//! SNK Prehistoric Isle (`prehisle`, 1989) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 @ 9 MHz (`18 MHz / 2`), VBlank IRQ4 (autovector).
//! - Audio CPU: Zilog Z80 @ 4 MHz, NMI triggered by main-to-sound command latch,
//!   maskable IRQ driven by YM3812 timer status.
//! - Sound chips: Yamaha YM3812 (OPL2) @ 4 MHz + NEC uPD7759 ADPCM @ 640 kHz
//!   (standalone ROM mode).
//! - Video: `256 x 224` visible (`384 x 264` total @ 6 MHz pixel clock = 59.1856 Hz),
//!   1024-entry RGBx444 palette, ROM-based 16x16 background tilemap (`1024 x 32`),
//!   RAM-based 16x16 foreground tilemap (`256 x 32`), 8x8 text layer (`32 x 32`),
//!   and 256 16x16 sprites with per-layer priority masking.
//!
//! Derived from audited MAME `mame0289` (`src/mame/snk/prehisle.cpp`, BSD-3-Clause,
//! Bryan McPhail).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, UPD7759, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for SNK Prehistoric Isle hardware.
pub const DRIVER_ID: &str = "prehisle";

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

/// Constructs a Prehistoric Isle board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PrehisleBoard::new(rom_set, config)?))
}

#[inline]
fn decode_rgbx444(word: u16) -> [u8; 4] {
    let r4 = ((word >> 12) & 0x0F) as u8;
    let g4 = ((word >> 8) & 0x0F) as u8;
    let b4 = ((word >> 4) & 0x0F) as u8;
    [(r4 << 4) | r4, (g4 << 4) | g4, (b4 << 4) | b4, 0xFF]
}

/// Decodes MAME `gfx_8x8x4_packed_msb` tiles (32 bytes per 8x8 tile -> 64 chunky bytes).
fn decode_8x8_packed_msb(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 32;
    let mut out = vec![0u8; count * 64];
    for t in 0..count {
        let src = &rom[t * 32..(t + 1) * 32];
        let dst = &mut out[t * 64..(t + 1) * 64];
        for (i, &b) in src.iter().enumerate() {
            dst[i * 2] = b >> 4;
            dst[i * 2 + 1] = b & 0x0F;
        }
    }
    (out, count)
}

/// Decodes MAME `gfx_8x8x4_col_2x2_group_packed_msb` tiles (128 bytes per 16x16 tile -> 256 bytes).
///
/// Left 8x16 half occupies bytes `0..64`, right 8x16 half occupies bytes `64..128`,
/// 4 bytes per row with high nibble as left pixel and low nibble as right pixel.
fn decode_16x16_col_2x2_packed_msb(rom: &[u8]) -> (Vec<u8>, usize) {
    let count = rom.len() / 128;
    let mut out = vec![0u8; count * 256];
    for t in 0..count {
        let src = &rom[t * 128..(t + 1) * 128];
        let dst = &mut out[t * 256..(t + 1) * 256];
        for y in 0..16 {
            let row_dst = &mut dst[y * 16..(y + 1) * 16];
            for col_byte in 0..4 {
                let lb = src[y * 4 + col_byte];
                row_dst[col_byte * 2] = lb >> 4;
                row_dst[col_byte * 2 + 1] = lb & 0x0F;

                let rb = src[64 + y * 4 + col_byte];
                row_dst[8 + col_byte * 2] = rb >> 4;
                row_dst[8 + col_byte * 2 + 1] = rb & 0x0F;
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

struct AudioSub {
    rom: Vec<u8>,
    upd_rom: Vec<u8>,
    ram: Vec<u8>,
    soundlatch: u8,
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

impl AudioSub {
    fn new(rom: Vec<u8>, upd_rom: Vec<u8>) -> Self {
        Self {
            rom,
            upd_rom,
            ram: vec![0u8; 0x800],
            soundlatch: 0,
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

impl Stateful for AudioSub {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PAUD", 2, |io, v| {
            self.ram.state(io);
            self.soundlatch.state(io);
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

impl Z80Bus for AudioSub {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0xEFFF => self.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xF000..=0xF7FF => self.ram[usize::from(address - 0xF000)],
            0xF800 => self.soundlatch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xF000..=0xF7FF).contains(&address) {
            self.ram[usize::from(address - 0xF000)] = value;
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
            0x40 => {
                // MAME upd_port_w: port_w(data); start_w(0); start_w(1).
                self.upd.write_port(value);
                if !self.upd.is_reset() && !self.upd.busy() {
                    let _ = self.upd.start_phrase(value, &self.upd_rom);
                }
            }
            0x80 => {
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

struct PrehisleState {
    main_rom: Vec<u8>,
    bgtilemap_rom: Vec<u8>,
    chars: Vec<u8>,
    chars_count: usize,
    bgtiles: Vec<u8>,
    bgtiles_count: usize,
    fgtiles: Vec<u8>,
    fgtiles_count: usize,
    sprites: Vec<u8>,
    sprites_count: usize,

    wram: Vec<u8>,
    tx_vram: Vec<u16>,
    spriteram: Vec<u16>,
    fg_vram: Vec<u16>,
    pal_raw: Vec<u16>,
    palette: Vec<[u8; 4]>,

    bg_scrollx: u16,
    bg_scrolly: u16,
    fg_scrollx: u16,
    fg_scrolly: u16,
    invert_controls: u8,
    flip_screen: bool,
    in_vblank: bool,
    irq4_pending: bool,

    audio_cpu: Z80Cpu,
    audio: AudioSub,
    line_m68k_start: u64,
    line_z80_start: u64,

    input: FrameInput,
    cfg: DriverConfig,
}

impl PrehisleState {
    fn reset(&mut self) {
        self.wram.fill(0);
        self.tx_vram.fill(0);
        self.spriteram.fill(0);
        self.fg_vram.fill(0);
        self.pal_raw.fill(0);
        self.palette.fill([0, 0, 0, 0xFF]);
        self.bg_scrollx = 0;
        self.bg_scrolly = 0;
        self.fg_scrollx = 0;
        self.fg_scrolly = 0;
        self.invert_controls = 0;
        self.flip_screen = false;
        self.in_vblank = false;
        self.irq4_pending = false;
        self.audio_cpu = crate::z80::power_on();
        self.audio.reset();
        self.line_m68k_start = 0;
        self.line_z80_start = 0;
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
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::BTN3) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_coin(&self) -> u8 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut v = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            v &= !0x04;
        }
        if p1.has(ArcadePad::TEST) || self.input.service_active {
            v &= !0x08;
        }
        v
    }

    fn read_dsw0(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.cfg.dip_a != 0 {
            v ^= self.cfg.dip_a;
        } else if self.input.dip_a != 0 {
            v ^= self.input.dip_a;
        }
        v
    }

    fn read_dsw1(&self) -> u8 {
        let mut v = 0x7Fu8; // Standard difficulty, Demo Sounds On, 100K/200K, Continue Yes.
        match self.cfg.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => v = (v & !0x03) | 0x02,
            Difficulty::Normal => v = (v & !0x03) | 0x03,
            Difficulty::Hard => v = (v & !0x03) | 0x01,
            Difficulty::Hardest => v &= !0x03,
        }
        if self.cfg.dip_b != 0 {
            v ^= self.cfg.dip_b & 0x7F;
        } else if self.input.dip_b != 0 {
            v ^= self.input.dip_b & 0x7F;
        }
        // Bit 7: VBLANK active low (0 during VBlank, 1 during active display).
        if !self.in_vblank {
            v |= 0x80;
        }
        v
    }

    fn write_pal_word(&mut self, idx: usize, val: u16) {
        if idx < self.pal_raw.len() {
            self.pal_raw[idx] = val;
            self.palette[idx] = decode_rgbx444(val);
        }
    }

    fn read_word_internal(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match a {
            0x00_0000..=0x03_FFFF => read_be_u16(&self.main_rom, a as usize),
            0x07_0000..=0x07_3FFF => read_be_u16(&self.wram, (a - 0x07_0000) as usize),
            0x09_0000..=0x09_07FF => self.tx_vram[((a - 0x09_0000) >> 1) as usize],
            0x0A_0000..=0x0A_07FF => self.spriteram[((a - 0x0A_0000) >> 1) as usize],
            0x0B_0000..=0x0B_3FFF => self.fg_vram[((a - 0x0B_0000) >> 1) as usize],
            0x0D_0000..=0x0D_07FF => self.pal_raw[((a - 0x0D_0000) >> 1) as usize],
            0x0E_0010 => u16::from(self.encode_player(1)),
            0x0E_0020 => u16::from(self.read_coin()),
            0x0E_0040 => u16::from(self.encode_player(0) ^ self.invert_controls),
            0x0E_0042 => u16::from(self.read_dsw0()),
            0x0E_0044 => u16::from(self.read_dsw1()),
            _ => 0xFFFF,
        }
    }

    fn write_word_internal(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0xFF_FFFE;
        match a {
            0x07_0000..=0x07_3FFF => {
                let off = (a - 0x07_0000) as usize;
                let [hi, lo] = val.to_be_bytes();
                self.wram[off] = hi;
                self.wram[off + 1] = lo;
            }
            0x09_0000..=0x09_07FF => {
                self.tx_vram[((a - 0x09_0000) >> 1) as usize] = val;
            }
            0x0A_0000..=0x0A_07FF => {
                self.spriteram[((a - 0x0A_0000) >> 1) as usize] = val;
            }
            0x0B_0000..=0x0B_3FFF => {
                self.fg_vram[((a - 0x0B_0000) >> 1) as usize] = val;
            }
            0x0D_0000..=0x0D_07FF => {
                self.write_pal_word(((a - 0x0D_0000) >> 1) as usize, val);
            }
            0x0F_0000 => self.fg_scrolly = val,
            0x0F_0010 => self.fg_scrollx = val,
            0x0F_0020 => self.bg_scrolly = val,
            0x0F_0030 => self.bg_scrollx = val,
            0x0F_0046 => self.invert_controls = if val != 0 { 0xFF } else { 0x00 },
            0x0F_0050 | 0x0F_0052 => {} // Coin counters 0/1.
            0x0F_0060 => self.flip_screen = (val & 0x01) != 0,
            0x0F_0070 => {
                self.sync_audio_to_m68k(at);
                self.audio.soundlatch = (val & 0xFF) as u8;
                self.audio.nmi_pending = true;
            }
            _ => {}
        }
    }

    fn write_byte_internal(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0xFF_FFFF;
        let even = (a & 1) == 0;
        match a {
            0x07_0000..=0x07_3FFF => {
                self.wram[(a - 0x07_0000) as usize] = val;
            }
            0x09_0000..=0x09_07FF => {
                let idx = ((a - 0x09_0000) >> 1) as usize;
                if even {
                    write_u16_hi(&mut self.tx_vram[idx], val);
                } else {
                    write_u16_lo(&mut self.tx_vram[idx], val);
                }
            }
            0x0A_0000..=0x0A_07FF => {
                let idx = ((a - 0x0A_0000) >> 1) as usize;
                if even {
                    write_u16_hi(&mut self.spriteram[idx], val);
                } else {
                    write_u16_lo(&mut self.spriteram[idx], val);
                }
            }
            0x0B_0000..=0x0B_3FFF => {
                let idx = ((a - 0x0B_0000) >> 1) as usize;
                if even {
                    write_u16_hi(&mut self.fg_vram[idx], val);
                } else {
                    write_u16_lo(&mut self.fg_vram[idx], val);
                }
            }
            0x0D_0000..=0x0D_07FF => {
                let idx = ((a - 0x0D_0000) >> 1) as usize;
                let mut w = self.pal_raw[idx];
                if even {
                    write_u16_hi(&mut w, val);
                } else {
                    write_u16_lo(&mut w, val);
                }
                self.write_pal_word(idx, w);
            }
            0x0F_0000..=0x0F_0001 => {
                if even {
                    write_u16_hi(&mut self.fg_scrolly, val);
                } else {
                    write_u16_lo(&mut self.fg_scrolly, val);
                }
            }
            0x0F_0010..=0x0F_0011 => {
                if even {
                    write_u16_hi(&mut self.fg_scrollx, val);
                } else {
                    write_u16_lo(&mut self.fg_scrollx, val);
                }
            }
            0x0F_0020..=0x0F_0021 => {
                if even {
                    write_u16_hi(&mut self.bg_scrolly, val);
                } else {
                    write_u16_lo(&mut self.bg_scrolly, val);
                }
            }
            0x0F_0030..=0x0F_0031 => {
                if even {
                    write_u16_hi(&mut self.bg_scrollx, val);
                } else {
                    write_u16_lo(&mut self.bg_scrollx, val);
                }
            }
            0x0F_0046..=0x0F_0047 => {
                self.invert_controls = if val != 0 { 0xFF } else { 0x00 };
            }
            0x0F_0050..=0x0F_0053 => {}
            0x0F_0060..=0x0F_0061 => {
                if !even {
                    self.flip_screen = (val & 0x01) != 0;
                }
            }
            0x0F_0070..=0x0F_0071 => {
                self.sync_audio_to_m68k(at);
                self.audio.soundlatch = val;
                self.audio.nmi_pending = true;
            }
            _ => {}
        }
    }

    fn render_frame(&self, fb: &mut Framebuffer, prio: &mut [u8]) {
        let rgba = fb.rgba_mut();
        prio.fill(0);

        let flip = self.flip_screen;
        let bg_sx = usize::from(self.bg_scrollx);
        let bg_sy = usize::from(self.bg_scrolly);
        let fg_sx = usize::from(self.fg_scrollx);
        let fg_sy = usize::from(self.fg_scrolly);

        // Layer 1: ROM-based background tilemap (1024x32 of 16x16, SCAN_COLS, opaque, prio |= 1).
        if self.bgtiles_count > 0 && self.bgtilemap_rom.len() >= 0x10000 {
            for fb_y in 0..SCREEN_H {
                let sy = if flip { 255 - (fb_y + VIS_Y0) } else { fb_y + VIS_Y0 };
                let map_y = (sy + bg_sy) & 0x1FF;
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let dst_row = fb_y * SCREEN_W;
                for fb_x in 0..SCREEN_W {
                    let sx = if flip { 255 - fb_x } else { fb_x };
                    let map_x = (sx + bg_sx) & 0x3FFF;
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let tile_index = tile_col * 32 + tile_row;
                    let offs = tile_index * 2;
                    let attr = (usize::from(self.bgtilemap_rom[offs]) << 8)
                        | usize::from(self.bgtilemap_rom[offs + 1]);
                    let code = (attr & 0x7FF) % self.bgtiles_count;
                    let color = attr >> 12;
                    let tx = if (attr & 0x800) != 0 { 15 - fine_x } else { fine_x };
                    let pen = self.bgtiles[code * 256 + fine_y * 16 + tx];
                    let pal_idx = 768 + color * 16 + usize::from(pen);
                    let px_idx = dst_row + fb_x;
                    prio[px_idx] = 1;
                    let off = px_idx * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                }
            }
        }

        // Layer 2: RAM-based foreground tilemap (256x32 of 16x16, SCAN_COLS, transpen 15, prio |= 2).
        if self.fgtiles_count > 0 {
            for fb_y in 0..SCREEN_H {
                let sy = if flip { 255 - (fb_y + VIS_Y0) } else { fb_y + VIS_Y0 };
                let map_y = (sy + fg_sy) & 0x1FF;
                let tile_row = map_y >> 4;
                let fine_y = map_y & 15;
                let dst_row = fb_y * SCREEN_W;
                for fb_x in 0..SCREEN_W {
                    let sx = if flip { 255 - fb_x } else { fb_x };
                    let map_x = (sx + fg_sx) & 0x0FFF;
                    let tile_col = map_x >> 4;
                    let fine_x = map_x & 15;
                    let tile_index = tile_col * 32 + tile_row;
                    let attr = usize::from(self.fg_vram[tile_index]);
                    let code = (attr & 0x7FF) % self.fgtiles_count;
                    let color = attr >> 12;
                    let ty = if (attr & 0x800) != 0 { 15 - fine_y } else { fine_y };
                    let pen = self.fgtiles[code * 256 + ty * 16 + fine_x];
                    if pen == 15 {
                        continue;
                    }
                    let pal_idx = 512 + color * 16 + usize::from(pen);
                    let px_idx = dst_row + fb_x;
                    prio[px_idx] |= 2;
                    let off = px_idx * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                }
            }
        }

        // Layer 3: Text tilemap (32x32 of 8x8, SCAN_ROWS, transpen 15, prio |= 4).
        if self.chars_count > 0 {
            for fb_y in 0..SCREEN_H {
                let sy = if flip { 255 - (fb_y + VIS_Y0) } else { fb_y + VIS_Y0 };
                let tile_row = sy >> 3;
                let fine_y = sy & 7;
                let dst_row = fb_y * SCREEN_W;
                for fb_x in 0..SCREEN_W {
                    let sx = if flip { 255 - fb_x } else { fb_x };
                    let tile_col = sx >> 3;
                    let fine_x = sx & 7;
                    let tile_index = tile_row * 32 + tile_col;
                    let attr = usize::from(self.tx_vram[tile_index]);
                    let code = (attr & 0xFFF) % self.chars_count;
                    let color = attr >> 12;
                    let pen = self.chars[code * 64 + fine_y * 8 + fine_x];
                    if pen == 15 {
                        continue;
                    }
                    let pal_idx = color * 16 + usize::from(pen);
                    let px_idx = dst_row + fb_x;
                    prio[px_idx] |= 4;
                    let off = px_idx * 4;
                    rgba[off..off + 4].copy_from_slice(&self.palette[pal_idx]);
                }
            }
        }

        // Layer 4: Sprites (256 entries, drawn back-to-front from offs=1020 down to 0).
        // Per MAME prehisle.cpp: priority = GFX_PMASK_4 | ((color < 4) ? 0 : GFX_PMASK_2).
        if self.sprites_count > 0 {
            let mut offs = 1024isize - 4;
            while offs >= 0 {
                let i = offs as usize;
                let attr = self.spriteram[i + 2];
                let code = usize::from(attr & 0x1FFF) % self.sprites_count;
                let color = usize::from(self.spriteram[i + 3] >> 12);
                let block_mask: u8 = if color < 4 { 0x04 } else { 0x06 };
                let mut flipx = (attr & 0x4000) != 0;
                let mut flipy = (attr & 0x8000) != 0;
                let raw_sx = i32::from(self.spriteram[i + 1] & 0x1FF);
                let raw_sy = i32::from(self.spriteram[i] & 0x1FF);
                let mut sx = if (raw_sx & 0x100) != 0 { -0x100 + (raw_sx & 0xFF) } else { raw_sx };
                let mut sy = if (raw_sy & 0x100) != 0 { -0x100 + (raw_sy & 0xFF) } else { raw_sy };

                if flip {
                    sx = 240 - sx;
                    sy = 240 - sy;
                    flipx = !flipx;
                    flipy = !flipy;
                }

                let tile_base = code * 256;
                let pal_base = 256 + color * 16;
                for dy in 0..16i32 {
                    let py = sy + dy;
                    if py < VIS_Y0 as i32 || py >= VIS_Y1 as i32 {
                        continue;
                    }
                    let fb_y = (py - VIS_Y0 as i32) as usize;
                    let ty = if flipy { 15 - dy as usize } else { dy as usize };
                    let src_row = tile_base + ty * 16;
                    let dst_row = fb_y * SCREEN_W;
                    for dx in 0..16i32 {
                        let px = sx + dx;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let tx = if flipx { 15 - dx as usize } else { dx as usize };
                        let pen = self.sprites[src_row + tx];
                        if pen == 15 {
                            continue;
                        }
                        let px_idx = dst_row + px as usize;
                        if (prio[px_idx] & block_mask) == 0 {
                            let off = px_idx * 4;
                            rgba[off..off + 4]
                                .copy_from_slice(&self.palette[pal_base + usize::from(pen)]);
                        }
                    }
                }
                offs -= 4;
            }
        }
    }
}

impl M68kBus for PrehisleState {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0xFF_FFFF;
        match a {
            0x00_0000..=0x03_FFFF => self.main_rom.get(a as usize).copied().unwrap_or(0xFF),
            0x07_0000..=0x07_3FFF => self.wram[(a - 0x07_0000) as usize],
            0x0E_0041 => self.encode_player(0) ^ self.invert_controls,
            _ => {
                let w = self.read_word_internal(a & !1);
                if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_word_internal(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, at: u64) {
        self.write_byte_internal(addr, val, at);
    }

    fn write_word(&mut self, addr: u32, val: u16, at: u64) {
        self.write_word_internal(addr, val, at);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.irq4_pending { 4 } else { 0 }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.irq4_pending { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.irq4_pending = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0xFF_FFFF;
        matches!(a, 0x00_0000..=0x03_FFFF | 0x07_0000..=0x07_3FFF)
    }
}

/// Complete SNK Prehistoric Isle (`prehisle`) arcade board driver.
pub struct PrehisleBoard {
    rom_set: &'static RomSetDesc,
    main_cpu: M68kCpu,
    state: PrehisleState,
    fb: Framebuffer,
    prio_buf: Vec<u8>,
    mixer: AudioMixer,
    audio_accum: u64,
    frame_count: u64,
}

impl PrehisleBoard {
    /// Builds a Prehistoric Isle board instance from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let bgtiles_rom = rom_set.require_region("bgtiles")?;
        let fgtiles_rom = rom_set.require_region("fgtiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let bgtilemap_rom = rom_set.require_region("bgtilemap")?.to_vec();
        let upd_rom = rom_set.require_region("upd")?.to_vec();

        let (chars, chars_count) = decode_8x8_packed_msb(chars_rom);
        let (bgtiles, bgtiles_count) = decode_16x16_col_2x2_packed_msb(bgtiles_rom);
        let (fgtiles, fgtiles_count) = decode_16x16_col_2x2_packed_msb(fgtiles_rom);
        let (sprites, sprites_count) = decode_16x16_col_2x2_packed_msb(sprites_rom);

        let state = PrehisleState {
            main_rom,
            bgtilemap_rom,
            chars,
            chars_count,
            bgtiles,
            bgtiles_count,
            fgtiles,
            fgtiles_count,
            sprites,
            sprites_count,
            wram: vec![0u8; 0x4000],
            tx_vram: vec![0u16; 0x400],
            spriteram: vec![0u16; 0x400],
            fg_vram: vec![0u16; 0x2000],
            pal_raw: vec![0u16; 0x400],
            palette: vec![[0, 0, 0, 0xFF]; 0x400],
            bg_scrollx: 0,
            bg_scrolly: 0,
            fg_scrollx: 0,
            fg_scrolly: 0,
            invert_controls: 0,
            flip_screen: false,
            in_vblank: false,
            irq4_pending: false,
            audio_cpu: crate::z80::power_on(),
            audio: AudioSub::new(audio_rom, upd_rom),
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
            prio_buf: vec![0u8; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_accum: 0,
            frame_count: 0,
        };
        board.reset();
        Ok(board)
    }
}

impl ArcadeDriver for PrehisleBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        "MC68000 @ 9 MHz + Z80 @ 4 MHz + YM3812 @ 4 MHz + uPD7759 @ 640 kHz (256x224)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        self.state.audio.render_audio = render_audio;
        self.state.audio.ym_buf.clear();
        self.state.audio.upd_buf.clear();

        let pct = u64::from(self.state.cfg.cpu_speed_percent.clamp(25, 400));
        let m68k_per_line = (M68K_CYCLES_PER_LINE * pct / 100).max(16);

        for line in 0..TOTAL_LINES {
            self.state.in_vblank = !(VIS_Y0..VIS_Y1).contains(&line);
            if line == VIS_Y1 {
                self.state.irq4_pending = true;
                self.main_cpu.invalidate_irq_cache();
            }

            let m68k_start = self.main_cpu.cycles();
            let z80_start = self.state.audio_cpu.cycles();
            self.state.line_m68k_start = m68k_start;
            self.state.line_z80_start = z80_start;

            let m68k_target = m68k_start.saturating_add(m68k_per_line);
            self.main_cpu.run(&mut self.state, m68k_target);

            let z80_target = z80_start.saturating_add(Z80_CYCLES_PER_LINE);
            if z80_target > self.state.audio_cpu.cycles() {
                self.state.audio_cpu.run(&mut self.state.audio, z80_target);
            }
            self.state.audio.sync_ym_to(self.state.audio_cpu.cycles());
            self.state.audio.step_upd_line();
        }

        if render_video {
            self.state.render_frame(&mut self.fb, &mut self.prio_buf);
        }

        self.audio_accum += u64::from(DEFAULT_SAMPLE_RATE) * FRAME_PIXELS;
        let out_frames = (self.audio_accum / PIXEL_CLOCK_HZ) as usize;
        self.audio_accum %= PIXEL_CLOCK_HZ;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            // MAME routes: YM3812 @ 1.0 (256/256), uPD7759 @ 0.90 (230/256).
            self.mixer.mix_resampled_mono(&self.state.audio.ym_buf, route(1.0, OPL));
            self.mixer.mix_resampled_mono(&self.state.audio.upd_buf, route(0.90, UPD7759));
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
        260
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PRHI", 1, |io, _| {
            self.main_cpu.state(io);
            self.state.wram.state(io);
            self.state.tx_vram.state(io);
            self.state.spriteram.state(io);
            self.state.fg_vram.state(io);
            self.state.pal_raw.state(io);
            self.state.bg_scrollx.state(io);
            self.state.bg_scrolly.state(io);
            self.state.fg_scrollx.state(io);
            self.state.fg_scrolly.state(io);
            self.state.invert_controls.state(io);
            self.state.flip_screen.state(io);
            self.state.in_vblank.state(io);
            self.state.irq4_pending.state(io);
            self.state.audio_cpu.state(io);
            self.state.audio.state(io);
            self.state.line_m68k_start.state(io);
            self.state.line_z80_start.state(io);
            self.mixer.state(io);
            self.audio_accum.state(io);
            self.frame_count.state(io);
        });
        if io.loading() {
            for (idx, &raw) in self.state.pal_raw.iter().enumerate() {
                self.state.palette[idx] = decode_rgbx444(raw);
            }
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.wram)
    }
}

#[cfg(test)]
mod tests {
    use cab_rom::{EmptyRomSource, build_stored_zip, load_rom_set};

    use super::*;
    use crate::namco_snk::snk_mod::prehisle_roms;

    #[test]
    fn prehisle_manifest_registers_all_5_sets() {
        assert_eq!(prehisle_roms::ROM_SETS.len(), 5);
        let names: Vec<&str> = prehisle_roms::ROM_SETS.iter().map(|s| s.shortname).collect();
        assert_eq!(names, vec!["prehisle", "prehisleu", "prehislek", "gensitou", "prehisleb"]);
        assert_eq!(prehisle_roms::ROM_SETS[0].parent, None);
        for desc in &prehisle_roms::ROM_SETS[1..] {
            assert_eq!(desc.parent, Some("prehisle"));
        }
    }

    #[test]
    fn prehisle_rgbx444_decodes_expected_channels() {
        assert_eq!(decode_rgbx444(0xF000), [0xFF, 0x00, 0x00, 0xFF]);
        assert_eq!(decode_rgbx444(0x0F00), [0x00, 0xFF, 0x00, 0xFF]);
        assert_eq!(decode_rgbx444(0x00F0), [0x00, 0x00, 0xFF, 0xFF]);
        assert_eq!(decode_rgbx444(0x000F), [0x00, 0x00, 0x00, 0xFF]);
    }

    #[test]
    fn prehisle_synthetic_board_steps_and_roundtrips_savestate() {
        // Build minimal synthetic 68000 program: initial SP=0x074000, PC=0x000010,
        // write palette entry 0 = 0xF000, write text tile, idle loop.
        let mut main_hi = vec![0u8; 0x20000];
        let mut main_lo = vec![0u8; 0x20000];
        let mut put_word = |addr: usize, w: u16| {
            let idx = addr >> 1;
            main_hi[idx] = (w >> 8) as u8;
            main_lo[idx] = w as u8;
        };
        put_word(0x00, 0x0007);
        put_word(0x02, 0x4000);
        put_word(0x04, 0x0000);
        put_word(0x06, 0x0010);
        // 0x0010: BRA.S 0x0010 (0x60FE)
        put_word(0x10, 0x60FE);

        let audio = vec![0x76u8; 0x10000]; // HALT
        let chars = vec![0x11u8; 0x08000];
        let bgtiles = vec![0x22u8; 0x40000];
        let fgtiles = vec![0xFFu8; 0x40000];
        let sprites_a = vec![0xFFu8; 0x80000];
        let sprites_b = vec![0xFFu8; 0x20000];
        let bgmap = vec![0x00u8; 0x10000];
        let upd = vec![0x00u8; 0x20000];

        let zip = build_stored_zip(&[
            ("gt-e2.2h", &main_hi),
            ("gt-e3.3h", &main_lo),
            ("gt1.1", &audio),
            ("gt15.b15", &chars),
            ("pi8914.b14", &bgtiles),
            ("pi8916.h16", &fgtiles),
            ("pi8910.k14", &sprites_a),
            ("gt5.5", &sprites_b),
            ("gt11.11", &bgmap),
            ("gt4.4", &upd),
        ]);
        let loaded = load_rom_set(prehisle_roms::ROM_SETS[0], &zip, &EmptyRomSource)
            .expect("synthetic prehisle load");
        let mut board = PrehisleBoard::new(&loaded, &DriverConfig::default())
            .expect("synthetic prehisle board");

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
    fn prehisle_upd7759_plays_standalone_phrase_with_leading_dummy_byte() {
        let mut upd_rom = vec![0u8; 0x100];
        upd_rom[0] = 0x00;
        upd_rom[1..5].copy_from_slice(&[0x5A, 0xA5, 0x69, 0x55]);
        upd_rom[5..7].copy_from_slice(&0x0004u16.to_be_bytes());
        upd_rom[0x08] = 0x00; // mandatory dummy byte at entry * 2
        upd_rom[0x09] = 0x80 | 0x13;
        upd_rom[0x0A] = 0x1F;
        for b in &mut upd_rom[0x0B..0x1B] {
            *b = 0x6E;
        }
        upd_rom[0x1B] = 0x00;

        let mut audio = AudioSub::new(vec![0x76; 0x10000], upd_rom);
        audio.render_audio = true;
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
