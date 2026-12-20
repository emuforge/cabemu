//! Irem M80 arcade board driver (`matchit`, `shisen`, `shisena`, `matchitb`,
//! `sichuan2`, and `sichuan2a`).
//!
//! Hardware modeled from audited MAME `mame0289` (`src/mame/irem/m80.cpp`, BSD-3-Clause):
//! - Main CPU: NEC D780C-1 (Z80) at `3.579545 MHz` with 8 x 16 KiB banked ROM window
//!   (`0x8000..=0xBFFF`) and VBlank `HOLD_LINE` IRQ at scanline `256`;
//! - Sound CPU: NEC D780C-1 (Z80) at `3.579545 MHz` with open-collector IM 0 `RST` vector
//!   buffer (`RST 18h` from `soundlatch`, `RST 28h` from YM2151 IRQ) and scanline-driven
//!   NMI on every odd scanline (`V1`, 142 pulses/frame) feeding the 8-bit sample DAC;
//! - Sound hardware: Yamaha YM2151 (OPM) stereo FM synthesizer at `3.579545 MHz`
//!   (`55,930.39 Hz` native stereo rate) plus 8-bit unsigned R2R sample DAC (`Y3014B`)
//!   reading from the 256 KiB `"m72"` sample ROM (`sd.ic14`), resampled cleanly via
//!   [`AudioMixer::mix_resampled_stereo`];
//! - Video: Nanao KNA91H014 `512 x 256` (`64 x 32` 8x8 4bpp tiles, 8 selectable 4096-tile
//!   banks) at `55.0176 Hz` (`12 MHz / (768 * 284)`), `256`-entry 5-bit RGB palette RAM
//!   (`0xC800..=0xCAFF`), horizontal orientation (`ROT0`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2151::{CLOCKS_PER_SAMPLE as OPM_CLOCKS_PER_SAMPLE, Ym2151};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

pub use super::m80_roms::ROM_SETS;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Irem M80 hardware.
pub const DRIVER_ID: &str = "irem_m80";

/// Visible native framebuffer width in pixels (`64 * 8`).
const SCREEN_W: u32 = 512;
/// Visible native framebuffer height in pixels (`32 * 8`).
const SCREEN_H: u32 = 256;
/// Pixel clock frequency in Hz (`24 MHz / 2`).
const PIXEL_CLOCK_HZ: u64 = 12_000_000;
/// Total horizontal pixels per scanline (`96 * 8`).
const HTOTAL: u64 = 768;
/// Total scanlines per frame.
const VTOTAL: usize = 284;
/// First VBlank scanline where main Z80 IRQ is asserted.
const VBLANK_LINE: usize = 256;
/// Main Z80, sound Z80, and YM2151 clock frequency in Hz (`3.579545 MHz`).
const CPU_CLOCK_HZ: u64 = 3_579_545;
/// Exact vertical refresh rate in Hz (`12_000_000 / (768 * 284) = 55.01760563...`).
const REFRESH_HZ: f64 = (PIXEL_CLOCK_HZ as f64) / ((HTOTAL as f64) * (VTOTAL as f64));
/// Master clocks per native YM2151 stereo sample (`64`).
const OPM_SAMPLE_CYCLES: u64 = OPM_CLOCKS_PER_SAMPLE as u64;

/// Expands a 5-bit color channel (`0..=31`) to an 8-bit channel (`0..=255`).
#[inline]
const fn pal5bit(v: u8) -> u8 {
    let c = v & 0x1F;
    (c << 3) | (c >> 2)
}

/// Decodes M80 4bpp `8x8` tile ROM (`0x100000` bytes -> `32,768` chunky 8x8 tiles).
fn decode_m80_tiles(rom: &[u8]) -> Vec<u8> {
    let half = rom.len() / 2;
    let num_tiles = half / 16;
    let mut out = vec![0u8; num_tiles * 64];
    for tile in 0..num_tiles {
        let tile_off = tile * 16;
        for y in 0..8 {
            let off_l = tile_off + y;
            let off_r = tile_off + 8 + y;
            let lo_l = rom[off_l];
            let hi_l = rom[half + off_l];
            let lo_r = rom[off_r];
            let hi_r = rom[half + off_r];
            let row = tile * 64 + y * 8;
            for x in 0..4 {
                let shift_lo = 3 - x;
                let shift_hi = shift_lo + 4;
                let pl = (((lo_l >> shift_hi) & 1) << 3)
                    | (((lo_l >> shift_lo) & 1) << 2)
                    | (((hi_l >> shift_hi) & 1) << 1)
                    | ((hi_l >> shift_lo) & 1);
                let pr = (((lo_r >> shift_hi) & 1) << 3)
                    | (((lo_r >> shift_lo) & 1) << 2)
                    | (((hi_r >> shift_hi) & 1) << 1)
                    | ((hi_r >> shift_lo) & 1);
                out[row + x] = pl;
                out[row + 4 + x] = pr;
            }
        }
    }
    out
}

/// Negative-logic open-collector Z80 IM 0 `RST` vector buffer.
///
/// Pulling `rst18` clears D5 (`0xDF` = `RST 18h`); pulling `rst28` clears D4
/// (`0xEF` = `RST 28h`). When both are active, the vector combines to `0xCF` (`RST 08h`).
#[derive(Clone, Copy, Debug, Default)]
struct RstNegBuffer {
    mask: u8,
}

impl RstNegBuffer {
    const fn new() -> Self {
        Self { mask: 0 }
    }

    fn reset(&mut self) {
        self.mask = 0;
    }

    #[inline]
    fn set_rst18(&mut self, active: bool) {
        if active {
            self.mask |= 0x20;
        } else {
            self.mask &= !0x20;
        }
    }

    #[inline]
    fn set_rst28(&mut self, active: bool) {
        if active {
            self.mask |= 0x10;
        } else {
            self.mask &= !0x10;
        }
    }

    #[inline]
    const fn int_active(&self) -> bool {
        self.mask != 0
    }

    #[inline]
    const fn vector(&self) -> u8 {
        !self.mask
    }
}

impl Stateful for RstNegBuffer {
    fn state(&mut self, io: &mut StateIo) {
        self.mask.state(io);
    }
}

/// Separate-acknowledge 8-bit CPU-to-CPU sound command latch.
#[derive(Clone, Copy, Debug, Default)]
struct SoundLatch8 {
    value: u8,
    pending: bool,
}

impl SoundLatch8 {
    const fn new() -> Self {
        Self { value: 0, pending: false }
    }

    fn reset(&mut self) {
        self.value = 0;
        self.pending = false;
    }

    #[inline]
    fn write(&mut self, val: u8) {
        self.value = val;
        self.pending = true;
    }

    #[inline]
    const fn read_keep(&self) -> u8 {
        self.value
    }

    #[inline]
    fn acknowledge(&mut self) {
        self.pending = false;
    }
}

impl Stateful for SoundLatch8 {
    fn state(&mut self, io: &mut StateIo) {
        self.value.state(io);
        self.pending.state(io);
    }
}

/// Irem M80 sample ROM pointer and 8-bit unsigned R2R DAC (`Y3014B`).
#[derive(Clone, Copy, Debug)]
struct M80SampleDac {
    sample_addr: u32,
    dac_level: u8,
}

impl M80SampleDac {
    const fn new() -> Self {
        Self { sample_addr: 0, dac_level: 0x80 }
    }

    fn reset(&mut self) {
        self.sample_addr = 0;
        self.dac_level = 0x80;
    }

    /// Writes low (`offset == 0`) or high (`offset == 1`) byte of the 16-bit sample pointer
    /// addressing the 256 KiB `"m72"` sample ROM (`4`-byte alignment: `16 bits << 2 = 256 KiB`).
    #[inline]
    fn sample_addr_w(&mut self, offset: u8, data: u8) {
        let mut addr = self.sample_addr >> 2;
        if (offset & 1) != 0 {
            addr = (addr & 0x00FF) | (u32::from(data) << 8);
        } else {
            addr = (addr & 0xFF00) | u32::from(data);
        }
        self.sample_addr = addr << 2;
    }

    #[inline]
    fn sample_r(&self, sample_rom: &[u8]) -> u8 {
        if sample_rom.is_empty() {
            return 0x80;
        }
        sample_rom[(self.sample_addr as usize) % sample_rom.len()]
    }

    #[inline]
    fn sample_w(&mut self, data: u8) {
        self.dac_level = data;
        self.sample_addr = self.sample_addr.wrapping_add(1);
    }

    #[inline]
    const fn dac_i16(&self) -> i16 {
        (self.dac_level as i16 - 128) << 7
    }
}

impl Stateful for M80SampleDac {
    fn state(&mut self, io: &mut StateIo) {
        self.sample_addr.state(io);
        self.dac_level.state(io);
    }
}

/// Bus adapter for the M80 sound Z80 CPU.
struct M80SoundBus<'a> {
    sound_rom: &'a [u8],
    sample_rom: &'a [u8],
    sound_ram: &'a mut [u8; 0x0300],
    ym2151: &'a mut Ym2151,
    soundlatch: &'a mut SoundLatch8,
    rst_buf: &'a mut RstNegBuffer,
    sample_dac: &'a mut M80SampleDac,
}

impl Z80Bus for M80SoundBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => self.sound_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xFD00..=0xFFFF => self.sound_ram[usize::from(address - 0xFD00)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        if (0xFD00..=0xFFFF).contains(&address) {
            self.sound_ram[usize::from(address - 0xFD00)] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            p @ 0x00..=0x01 => self.ym2151.read_port(p & 1),
            0x80 => self.soundlatch.read_keep(),
            0x84 => self.sample_dac.sample_r(self.sample_rom),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            p @ 0x00..=0x01 => {
                self.ym2151.write_port(p & 1, value);
                self.rst_buf.set_rst28(self.ym2151.irq());
            }
            p @ 0x80..=0x81 => self.sample_dac.sample_addr_w(p & 1, value),
            0x82 => self.sample_dac.sample_w(value),
            0x83 => {
                self.soundlatch.acknowledge();
                self.rst_buf.set_rst18(false);
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.rst_buf.int_active()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.rst_buf.int_active() { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.rst_buf.vector()
    }
}

/// Complete Irem M80 sound subsystem (Z80 + YM2151 + M72 sample DAC + `AudioMixer`).
#[derive(Clone, Debug)]
struct M80Sound {
    cpu: Z80Cpu,
    sound_rom: Vec<u8>,
    sample_rom: Vec<u8>,
    sound_ram: [u8; 0x0300],
    ym2151: Ym2151,
    soundlatch: SoundLatch8,
    rst_buf: RstNegBuffer,
    sample_dac: M80SampleDac,
    ym_cycle_acc: u64,
    frame_sample_frac: u64,
    native_stereo: Vec<i16>,
    mixer: AudioMixer,
}

impl M80Sound {
    fn new(sound_rom: Vec<u8>, sample_rom: Vec<u8>) -> Self {
        let mut snd = Self {
            cpu: crate::z80::power_on(),
            sound_rom,
            sample_rom,
            sound_ram: [0; 0x0300],
            ym2151: Ym2151::new(),
            soundlatch: SoundLatch8::new(),
            rst_buf: RstNegBuffer::new(),
            sample_dac: M80SampleDac::new(),
            ym_cycle_acc: 0,
            frame_sample_frac: 0,
            native_stereo: Vec::with_capacity(2560),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        snd.reset();
        snd
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.sound_ram.fill(0);
        self.ym2151.reset();
        self.soundlatch.reset();
        self.rst_buf.reset();
        self.sample_dac.reset();
        self.ym_cycle_acc = 0;
        self.frame_sample_frac = 0;
        self.native_stereo.clear();
        self.mixer.reset();
    }

    fn begin_frame(&mut self) {
        self.native_stereo.clear();
    }

    fn write_soundlatch(&mut self, value: u8) {
        self.soundlatch.write(value);
        self.rst_buf.set_rst18(true);
    }

    fn pulse_nmi(&mut self) {
        self.cpu.nmi();
    }

    /// Advances the sound Z80 and YM2151 at its exact native clock (`3.579545 MHz`,
    /// 1 native stereo sample every 64 cycles).
    fn step_cycles(&mut self, cycles: u64, render_audio: bool) {
        let mut remaining = cycles;
        while remaining > 0 {
            let until_sample = OPM_SAMPLE_CYCLES - self.ym_cycle_acc;
            let chunk = remaining.min(until_sample);
            remaining -= chunk;

            let target = self.cpu.cycles() + chunk;
            let mut bus = M80SoundBus {
                sound_rom: &self.sound_rom,
                sample_rom: &self.sample_rom,
                sound_ram: &mut self.sound_ram,
                ym2151: &mut self.ym2151,
                soundlatch: &mut self.soundlatch,
                rst_buf: &mut self.rst_buf,
                sample_dac: &mut self.sample_dac,
            };
            self.cpu.run(&mut bus, target);

            self.ym_cycle_acc += chunk;
            if self.ym_cycle_acc >= OPM_SAMPLE_CYCLES {
                self.ym_cycle_acc -= OPM_SAMPLE_CYCLES;
                if render_audio {
                    let (yl, yr) = self.ym2151.step_sample();
                    // MAME's routes: 0.5 for each side of the YM2151, 0.25 for the DAC.
                    let dac = i32::from(self.sample_dac.dac_i16()) >> 2;
                    let l = (i32::from(yl) + dac).clamp(-32_768, 32_767) as i16;
                    let r = (i32::from(yr) + dac).clamp(-32_768, 32_767) as i16;
                    self.native_stereo.push(l);
                    self.native_stereo.push(r);
                } else {
                    self.ym2151.step_timers_only(1);
                }
                self.rst_buf.set_rst28(self.ym2151.irq());
            }
        }
    }

    fn finish_frame(&mut self, render_audio: bool) -> &[i16] {
        // Exact frame output count at 44,100 Hz for 55.0176056... Hz refresh rate.
        let hz_micro = (REFRESH_HZ * 1_000_000.0).round() as u64;
        self.frame_sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1_000_000;
        let out_frames = ((self.frame_sample_frac / hz_micro) as usize).max(1);
        self.frame_sample_frac %= hz_micro;

        self.mixer.begin_frame(out_frames);
        if render_audio && !self.native_stereo.is_empty() {
            self.mixer.mix_resampled_stereo(&self.native_stereo, route(0.50, YM2151));
        }
        self.mixer.finish_frame(render_audio)
    }
}

impl Stateful for M80Sound {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"M80S", 1, |io, _| {
            self.cpu.state(io);
            self.sound_ram.state(io);
            self.ym2151.state(io);
            self.soundlatch.state(io);
            self.rst_buf.state(io);
            self.sample_dac.state(io);
            self.ym_cycle_acc.state(io);
            self.frame_sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

/// Bus adapter exposing Irem M80 memory and I/O ports to the main Z80 CPU.
struct M80MainBus<'a> {
    main_rom: &'a [u8],
    work_ram: &'a mut [u8; 0x2000],
    videoram: &'a mut [u8; 0x1000],
    paletteram: &'a mut [u8; 0x0300],
    palette: &'a mut Palette,
    main_bank: &'a mut u8,
    gfx_bank: &'a mut u8,
    coin_counters: &'a mut [u32; 2],
    coin_prev: &'a mut [bool; 2],
    main_irq_pending: &'a mut bool,
    p1_port: u8,
    p2_port: u8,
    coin_port: u8,
    dsw1: u8,
    dsw2: u8,
    sound: &'a mut M80Sound,
    line_start_cycle: u64,
    line_sound_done: &'a mut u64,
    line_sound_budget: u64,
    cpu_speed_pct: u64,
    render_audio: bool,
}

impl M80MainBus<'_> {
    fn sync_sound_to(&mut self, at: u64) {
        let elapsed_main = at.saturating_sub(self.line_start_cycle);
        let desired = if self.cpu_speed_pct == 100 {
            elapsed_main
        } else {
            (elapsed_main * 100) / self.cpu_speed_pct
        }
        .min(self.line_sound_budget);
        if desired > *self.line_sound_done {
            let delta = desired - *self.line_sound_done;
            *self.line_sound_done = desired;
            self.sound.step_cycles(delta, self.render_audio);
        }
    }
}

impl Z80Bus for M80MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let bank_base = usize::from(*self.main_bank & 0x07) * 0x4000;
                let off = bank_base + usize::from(address - 0x8000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC800..=0xCAFF => self.paletteram[usize::from(address - 0xC800)],
            0xD000..=0xDFFF => self.videoram[usize::from(address - 0xD000)],
            0xE000..=0xFFFF => self.work_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC800..=0xCAFF => {
                let off = usize::from(address - 0xC800);
                self.paletteram[off] = value;
                let pen = off & 0xFF;
                let r = pal5bit(self.paletteram[pen]);
                let g = pal5bit(self.paletteram[pen + 0x100]);
                let b = pal5bit(self.paletteram[pen + 0x200]);
                self.palette.set_rgb(pen, r, g, b);
            }
            0xD000..=0xDFFF => {
                self.videoram[usize::from(address - 0xD000)] = value;
            }
            0xE000..=0xFFFF => {
                self.work_ram[usize::from(address - 0xE000)] = value;
            }
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match (port & 0xFF) as u8 {
            0x00 => self.dsw1,
            0x01 => self.dsw2,
            0x02 => self.p1_port,
            0x03 => self.p2_port,
            0x04 => self.coin_port,
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        match (port & 0xFF) as u8 {
            0x00 => {
                let c0 = (value & 0x02) != 0;
                let c1 = (value & 0x04) != 0;
                if c0 && !self.coin_prev[0] {
                    self.coin_counters[0] = self.coin_counters[0].wrapping_add(1);
                }
                if c1 && !self.coin_prev[1] {
                    self.coin_counters[1] = self.coin_counters[1].wrapping_add(1);
                }
                self.coin_prev[0] = c0;
                self.coin_prev[1] = c1;
            }
            0x01 => {
                self.sync_sound_to(at);
                self.sound.write_soundlatch(value);
            }
            0x02 => {
                *self.main_bank = value & 0x07;
                *self.gfx_bank = (value >> 3) & 0x07;
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.main_irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.main_irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.main_irq_pending = false;
        0xFF
    }
}

/// Complete Irem M80 arcade board driver.
pub struct M80Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: Z80Cpu,
    main_rom: Vec<u8>,
    work_ram: [u8; 0x2000],
    videoram: [u8; 0x1000],
    paletteram: [u8; 0x0300],
    main_bank: u8,
    gfx_bank: u8,
    coin_counters: [u32; 2],
    coin_prev: [bool; 2],
    main_irq_pending: bool,
    line_cycle_acc: u64,
    main_speed_rem: u64,
    sound: M80Sound,
    tiles: Vec<u8>,
    palette: Palette,
    fb: Framebuffer,
}

impl M80Driver {
    /// Creates a new Irem M80 board driver from a validated ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.require_region("soundcpu")?.to_vec();
        let tiles_raw = rom_set.require_region("tiles")?;
        let sample_rom = rom_set.require_region("m72")?.to_vec();

        let tiles = decode_m80_tiles(tiles_raw);
        let sound = M80Sound::new(sound_rom, sample_rom);

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: crate::z80::power_on(),
            main_rom,
            work_ram: [0; 0x2000],
            videoram: [0; 0x1000],
            paletteram: [0; 0x0300],
            main_bank: 0,
            gfx_bank: 0,
            coin_counters: [0; 2],
            coin_prev: [false; 2],
            main_irq_pending: false,
            line_cycle_acc: 0,
            main_speed_rem: 0,
            sound,
            tiles,
            palette: Palette::new(256),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        drv.reset();
        Ok(drv)
    }

    fn rebuild_palette(&mut self) {
        for pen in 0..256 {
            let r = pal5bit(self.paletteram[pen]);
            let g = pal5bit(self.paletteram[pen + 0x100]);
            let b = pal5bit(self.paletteram[pen + 0x200]);
            self.palette.set_rgb(pen, r, g, b);
        }
    }

    fn build_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let encode_pad = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::UP) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::RIGHT) {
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
            v
        };

        let p1_port = encode_pad(input.pads[0]);
        let p2_port = encode_pad(input.pads[1]);

        let mut coin_port = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            coin_port &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            coin_port &= !0x02;
        }
        if input.pads[0].has(ArcadePad::START) {
            coin_port &= !0x04;
        }
        if input.pads[1].has(ArcadePad::START) {
            coin_port &= !0x08;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            coin_port &= !0x10;
        }

        // DSW1 factory default: Timer Easy (0x03), Difficulty Easy (0x0C), Coinage 1C/1C (0xF0).
        let mut dsw1 = 0xFFu8;
        match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => dsw1 = (dsw1 & !0x0F) | 0x0F,
            Difficulty::Normal => dsw1 = (dsw1 & !0x0F) | 0x0A,
            Difficulty::Hard => dsw1 = (dsw1 & !0x0F) | 0x05,
            Difficulty::Hardest => dsw1 &= !0x0F,
            Difficulty::Default => {}
        }

        // DSW2 factory default: Flip Off (0x01), Demo Sounds On (0x00), Coin Chute Separate (0x00),
        // Nude/Unused On (0x08), Women Select/Unused Yes (0x10), Stop Off (0x20), 2P (0x40), Service Off (0x80).
        let mut dsw2 = 0xF9u8;
        if self.config.free_play {
            // Free Play requires Common Coin Chute (DSW2 bit 2 = 0x04) and DSW1 bits 4..7 = 0x00.
            dsw2 |= 0x04;
            dsw1 &= !0xF0;
        }

        if input.dip_a != 0 {
            dsw1 = input.dip_a;
        } else if self.config.dip_a != 0 {
            dsw1 = self.config.dip_a;
        }
        if input.dip_b != 0 {
            dsw2 = input.dip_b;
        } else if self.config.dip_b != 0 {
            dsw2 = self.config.dip_b;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dsw2 &= !0x80;
        }

        (p1_port, p2_port, coin_port, dsw1, dsw2)
    }

    fn render_frame(&mut self, flip_screen: bool) {
        let num_tiles = self.tiles.len() / 64;
        if num_tiles == 0 {
            self.fb.clear([0, 0, 0, 0xFF]);
            return;
        }
        let bank_base = usize::from(self.gfx_bank) << 12;
        let rgba = self.fb.rgba_mut();

        for ty in 0..32usize {
            for tx in 0..64usize {
                let offs = (ty * 64 + tx) * 2;
                let lo = usize::from(self.videoram[offs]);
                let hi = usize::from(self.videoram[offs + 1]);
                let code = (lo | ((hi & 0x0F) << 8) | bank_base) % num_tiles;
                let pal_base = hi & 0xF0;
                let tile_pixels = &self.tiles[code * 64..(code + 1) * 64];

                let dst_tx = if flip_screen { 63 - tx } else { tx };
                let dst_ty = if flip_screen { 31 - ty } else { ty };
                let base_x = dst_tx * 8;
                let base_y = dst_ty * 8;

                for py in 0..8usize {
                    let sy = if flip_screen { 7 - py } else { py };
                    let dst_row = (base_y + py) * (SCREEN_W as usize) * 4;
                    let src_row = sy * 8;
                    for px in 0..8usize {
                        let sx = if flip_screen { 7 - px } else { px };
                        let pen = usize::from(tile_pixels[src_row + sx]);
                        let color = self.palette.get(pal_base + pen);
                        let off = dst_row + (base_x + px) * 4;
                        rgba[off..off + 4].copy_from_slice(&color);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for M80Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Irem M80 (2x Z80 @ 3.58 MHz, YM2151 + 8-bit Sample DAC, 512x256)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.sound.begin_frame();
        let (p1_port, p2_port, coin_port, dsw1, dsw2) = self.build_ports(input);
        let cpu_speed_pct = u64::from(self.config.cpu_speed_percent.clamp(50, 300));

        // Frames run on the main CPU's clock from VBLANK start (line 256 of 284).
        let clock = CPU_CLOCK_HZ * cpu_speed_pct / 100;
        let (start, end) = crate::frame::bounds_rate(
            self.main_cpu.cycles(),
            clock,
            PIXEL_CLOCK_HZ,
            HTOTAL * VTOTAL as u64,
        );
        let span = end as i64 - start;
        let mut prev = start;
        for l in 0..VTOTAL {
            let line = (VBLANK_LINE + l) % VTOTAL;
            if l == 0 && start >= 0 {
                self.main_irq_pending = true;
            }
            // V1 periodic NMI on odd scanlines (1, 3, 5, ..., 283) for sample DAC playback.
            if (line & 1) == 1 {
                self.sound.pulse_nmi();
            }

            let line_end = start + span * (l as i64 + 1) / VTOTAL as i64;
            let base_line_cycles = (line_end - prev) as u64 * 100 / cpu_speed_pct;
            prev = line_end;
            let line_start_cycle = self.main_cpu.cycles();
            let target = line_end as u64;
            let mut line_sound_done = 0u64;

            {
                let mut bus = M80MainBus {
                    main_rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    paletteram: &mut self.paletteram,
                    palette: &mut self.palette,
                    main_bank: &mut self.main_bank,
                    gfx_bank: &mut self.gfx_bank,
                    coin_counters: &mut self.coin_counters,
                    coin_prev: &mut self.coin_prev,
                    main_irq_pending: &mut self.main_irq_pending,
                    p1_port,
                    p2_port,
                    coin_port,
                    dsw1,
                    dsw2,
                    sound: &mut self.sound,
                    line_start_cycle,
                    line_sound_done: &mut line_sound_done,
                    line_sound_budget: base_line_cycles,
                    cpu_speed_pct,
                    render_audio,
                };

                crate::trace::run_z80(&mut self.main_cpu, &mut bus, target);
            }

            if base_line_cycles > line_sound_done {
                self.sound.step_cycles(base_line_cycles - line_sound_done, render_audio);
            }
        }

        if render_video {
            let flip_screen = (!dsw2 & 0x01) != 0;
            self.render_frame(flip_screen);
        }
        let _ = self.sound.finish_frame(render_audio);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.paletteram.fill(0);
        self.main_bank = 0;
        self.gfx_bank = 0;
        self.coin_counters = [0; 2];
        self.coin_prev = [false; 2];
        self.main_irq_pending = false;
        self.line_cycle_acc = 0;
        self.main_speed_rem = 0;
        self.sound.reset();
        self.palette = Palette::new(256);
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"IM80", 1, |io, _| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.paletteram.state(io);
            self.main_bank.state(io);
            self.gfx_bank.state(io);
            self.coin_counters.state(io);
            self.coin_prev.state(io);
            self.main_irq_pending.state(io);
            self.line_cycle_acc.state(io);
            self.main_speed_rem.state(io);
            self.sound.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Factory function creating an [`M80Driver`] instance for `cab-drivers` registration.
///
/// # Errors
/// Returns an error if the ROM set is missing any required region.
pub fn create(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(M80Driver::new(rom_set, config)?))
}
