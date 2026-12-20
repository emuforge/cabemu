//! Jaleco HR-8847 Homerun hardware driver (`nhomerun`, `homerun`, `dynashot`, `ganjaja`).
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! `src/mame/jaleco/homerun.cpp` (BSD-3-Clause; Tomasz Slanina):
//! - Main CPU: Z80 at 5 MHz (`20 MHz / 4`), 16 KiB banked ROM at `$4000..=$7FFF`
//!   (bank selected by YM2203 Port B bits `7..=5`).
//! - PPI: Intel 8255A at I/O `$30..=$33` controlling scroll high bits, Y scroll, X scroll.
//! - Sound: YM2203 at 2.5 MHz (`20 MHz / 8`, Port A = DIPs, Port B = PRG/GFX banking)
//!   + NEC uPD7756 (`uPD7759` standalone-compatible) ADPCM speech synthesizer at 640 kHz.
//! - Video: 256x240 (`ROT0`, ~60.25 Hz, 328x253 raster), 64x64 8x8 2bpp NES-format tilemap,
//!   64 16x16 2bpp sprites, sprite-0 hit polling, mid-screen GFX bank switching rendered
//!   scanline-by-scanline, 64-entry RGB332 resistor-weighted palette RAM.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::DOUBLE;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_upd7759::{Mode as UpdMode, Upd7759};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    DecodedGfx, GfxLayout, Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "homerun";

const MASTER_CLOCK_HZ: u64 = 20_000_000;
const CPU_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 4; // 5_000_000 Hz
const YM2203_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 8; // 2_500_000 Hz
const UPD7756_CLOCK_HZ: u64 = 640_000;
const HTOTAL: u64 = 328;
const VTOTAL: u32 = 253;
const VIS_W: u32 = 256;
const VIS_H: u32 = 240;
const REFRESH_HZ: f64 = 5_000_000.0 / (328.0 * 253.0); // 60.252579 Hz
const BASE_FRAME_CYCLES: u64 = HTOTAL * (VTOTAL as u64); // 82_984

const TILE_LAYOUT: GfxLayout<'static> = GfxLayout {
    width: 8,
    height: 8,
    plane_offsets: &[64, 0],
    x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7],
    y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
    char_increment: 8 * 8 * 2,
};

const SPRITE_LAYOUT: GfxLayout<'static> = GfxLayout {
    width: 16,
    height: 16,
    plane_offsets: &[64, 0],
    x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
    y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 256, 264, 272, 280, 288, 296, 304, 312],
    char_increment: 8 * 8 * 2 * 4,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HomerunVariant {
    Homerun,
    Dynashot,
    Ganjaja,
}

impl HomerunVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "dynashot" => Self::Dynashot,
            "ganjaja" => Self::Ganjaja,
            _ => Self::Homerun,
        }
    }
}

#[inline]
const fn homerun_rgb332(raw: u8) -> [u8; 4] {
    let r = 0x21 * (raw & 1) + 0x47 * ((raw >> 1) & 1) + 0x97 * ((raw >> 2) & 1);
    let g = 0x21 * ((raw >> 3) & 1) + 0x47 * ((raw >> 4) & 1) + 0x97 * ((raw >> 5) & 1);
    let b = 0x47 * ((raw >> 6) & 1) + 0x97 * ((raw >> 7) & 1);
    [r, g, b, 0xFF]
}

/// Jaleco HR-8847 Homerun / Dynashot / Ganjaja arcade board state.
pub struct HomerunDriver {
    desc: &'static RomSetDesc,
    variant: HomerunVariant,

    main_rom: Vec<u8>,
    d7756_rom: Vec<u8>,
    tiles_gfx: DecodedGfx,
    sprites_gfx: DecodedGfx,

    cpu: Z80Cpu,
    videoram: [u8; 0x2000],
    spriteram: [u8; 0x100],
    paletteram: [u8; 0x40],
    work_ram: [u8; 0x2000],

    palette_rgb: [[u8; 4]; 64],

    // 8255A PPI latches and scroll state
    ppi_a: u8,
    ppi_b: u8,
    ppi_c: u8,
    ppi_ctrl: u8,
    scrollx: u16,
    scrolly: u16,

    // Banking & speech control
    gfx_ctrl: u8,
    ym_port_b: u8,
    control: u8,
    sample: u8,

    irq_pending: bool,
    scanline: u32,

    ym: Ym2203Runner,
    upd7756: Upd7759,
    upd_clock_accum: u64,
    upd_sample_accum: u64,
    upd_buf: Vec<i16>,

    mixer: AudioMixer,
    fb: Framebuffer,
    config: DriverConfig,
    audio_frac: u64,
}

/// Constructs a [`HomerunDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = HomerunVariant::from_shortname(rom_set.desc.shortname);
    let main_rom = rom_set.require_region("maincpu")?.to_vec();
    let d7756_rom =
        rom_set.region("d7756").map(ToOwned::to_owned).unwrap_or_else(|| vec![0; 0x8000]);
    let tiles_gfx = DecodedGfx::decode(rom_set.require_region("tiles")?, &TILE_LAYOUT);
    let sprites_gfx = DecodedGfx::decode(rom_set.require_region("sprites")?, &SPRITE_LAYOUT);

    let mut driver = HomerunDriver {
        desc: rom_set.desc,
        variant,
        main_rom,
        d7756_rom,
        tiles_gfx,
        sprites_gfx,
        cpu: crate::z80::power_on(),
        videoram: [0; 0x2000],
        spriteram: [0; 0x100],
        paletteram: [0; 0x40],
        work_ram: [0; 0x2000],
        palette_rgb: [[0, 0, 0, 0xFF]; 64],
        ppi_a: 0,
        ppi_b: 0,
        ppi_c: 0,
        ppi_ctrl: 0x9B,
        scrollx: 0,
        scrolly: 0,
        gfx_ctrl: 0,
        ym_port_b: 0,
        control: 0,
        sample: 0,
        irq_pending: false,
        scanline: 0,
        ym: Ym2203Runner::new(YM2203_CLOCK_HZ, 0.50, 0.50),
        upd7756: Upd7759::new(UpdMode::Standalone),
        upd_clock_accum: 0,
        upd_sample_accum: 0,
        upd_buf: Vec::with_capacity(1024),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
        config: *config,
        audio_frac: 0,
    };
    driver.reset();
    Ok(Box::new(driver))
}

impl HomerunDriver {
    fn rebuild_palette(&mut self) {
        for i in 0..64 {
            self.palette_rgb[i] = homerun_rgb332(self.paletteram[i]);
        }
    }

    fn write_scrollhi(&mut self, data: u8) {
        self.scrolly = (self.scrolly & 0x00FF) | ((u16::from(data) << 8) & 0x0100);
        self.scrollx = (self.scrollx & 0x00FF) | ((u16::from(data) << 7) & 0x0100);
    }

    fn write_scrolly(&mut self, data: u8) {
        self.scrolly = (self.scrolly & 0xFF00) | u16::from(data);
    }

    fn write_scrollx(&mut self, data: u8) {
        self.scrollx = (self.scrollx & 0xFF00) | u16::from(data);
    }

    fn write_ppi(&mut self, reg: u8, val: u8) {
        match reg & 3 {
            0 => {
                self.ppi_a = val;
                self.write_scrollhi(val);
            }
            1 => {
                self.ppi_b = val;
                self.write_scrolly(val);
            }
            2 => {
                self.ppi_c = val;
                self.write_scrollx(val);
            }
            _ => {
                if (val & 0x80) == 0 {
                    // 8255 Bit Set/Reset mode on Port C.
                    let bit = (val >> 1) & 7;
                    if (val & 1) != 0 {
                        self.ppi_c |= 1 << bit;
                    } else {
                        self.ppi_c &= !(1 << bit);
                    }
                    self.write_scrollx(self.ppi_c);
                } else {
                    self.ppi_ctrl = val;
                    self.ppi_a = 0;
                    self.ppi_b = 0;
                    self.ppi_c = 0;
                    self.write_scrollhi(0);
                    self.write_scrolly(0);
                    self.write_scrollx(0);
                }
            }
        }
    }

    fn read_ppi(&self, reg: u8) -> u8 {
        match reg & 3 {
            0 => self.ppi_a,
            1 => self.ppi_b,
            2 => self.ppi_c,
            _ => self.ppi_ctrl,
        }
    }

    fn write_control(&mut self, data: u8) {
        // Active-low /RESET on bit 5 (~data bit 5 = 0 -> reset active when bit 5 is 1),
        // active-low /START on bit 4 (start triggered on falling edge of bit 4).
        self.upd7756.set_reset((data & 0x20) != 0);
        self.upd7756.set_start((data & 0x10) == 0, &self.d7756_rom);
        self.control = data;
    }

    fn step_upd7756_cycles(&mut self, cpu_cycles: u64, render_audio: bool) {
        if cpu_cycles == 0 {
            return;
        }
        self.upd_clock_accum += cpu_cycles * UPD7756_CLOCK_HZ;
        let master_ticks = self.upd_clock_accum / CPU_CLOCK_HZ;
        self.upd_clock_accum %= CPU_CLOCK_HZ;
        if master_ticks == 0 {
            return;
        }

        if !render_audio {
            self.upd7756.step_clocks(master_ticks as u32, &self.d7756_rom);
            return;
        }

        let out_rate = u64::from(DEFAULT_SAMPLE_RATE);
        let mut rem = master_ticks;
        while rem > 0 {
            // Advance up to the next 44.1 kHz output sample point.
            let needed =
                (UPD7756_CLOCK_HZ.saturating_sub(self.upd_sample_accum)).div_ceil(out_rate).max(1);
            let step = rem.min(needed);
            let sample = self.upd7756.step_clocks(step as u32, &self.d7756_rom);
            rem -= step;
            self.upd_sample_accum += step * out_rate;
            while self.upd_sample_accum >= UPD7756_CLOCK_HZ {
                self.upd_sample_accum -= UPD7756_CLOCK_HZ;
                self.upd_buf.push(sample);
            }
        }
    }

    fn read_in0(&self, input: &FrameInput) -> u8 {
        let p2 = read_pad_with_stick(input, 1);
        let mut v = 0x08u8; // bit 3 = COIN2 active-low (1 = idle)
        if (p2 & ArcadePad::COIN) != 0 {
            v &= !0x08;
        }
        // Sprite-0 hit vs current raster scanline (NES-like collision flag)
        let spr0_y = i32::from(self.spriteram[0]) - 16 + 1;
        if (self.scanline as i32) > spr0_y {
            v |= 0x40;
        }
        // Bit 7: uPD7756 /BUSY (active-low: 1 = idle, 0 = busy; unused on dynashot)
        if self.variant != HomerunVariant::Dynashot && !self.upd7756.busy() {
            v |= 0x80;
        }
        v
    }

    fn read_in1(&self, input: &FrameInput) -> u8 {
        let p1 = read_pad_with_stick(input, 0);
        let mut v = 0x00u8; // active-high
        if (p1 & ArcadePad::UP) != 0 {
            v |= 0x01;
        }
        if (p1 & ArcadePad::DOWN) != 0 {
            v |= 0x02;
        }
        if (p1 & ArcadePad::RIGHT) != 0 {
            v |= 0x04;
        }
        if (p1 & ArcadePad::LEFT) != 0 {
            v |= 0x08;
        }
        if self.variant != HomerunVariant::Ganjaja {
            if (p1 & ArcadePad::START) != 0 {
                v |= 0x20;
            }
            if (p1 & ArcadePad::BTN1) != 0 {
                v |= 0x80;
            }
        } else {
            // Ganjaja uses Up/Down/Right for Rock/Paper/Scissors; map BTN1/BTN2 too if desired
            // while keeping bits 4-5 (hopper status) clear (0 = OK, non-zero = hopper error).
            if (p1 & ArcadePad::BTN1) != 0 {
                v |= 0x01;
            }
            if (p1 & ArcadePad::BTN2) != 0 {
                v |= 0x02;
            }
        }
        v
    }

    fn read_in2(&self, input: &FrameInput) -> u8 {
        let p1 = read_pad_with_stick(input, 0);
        let mut v = 0x00u8; // active-high
        if (p1 & ArcadePad::COIN) != 0 {
            v |= 0x20;
        }
        v
    }

    fn read_dsw(&self, input: &FrameInput) -> u8 {
        if input.dip_a != 0 {
            return input.dip_a;
        }
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.variant {
            HomerunVariant::Homerun => {
                // Default: Coin A 2C/1C (0x02), unused/unknown (0x7C), Coin B 1C/1C (0x80) -> 0xFE
                let mut v = 0xFEu8;
                if self.config.free_play {
                    v = (v & !0x03) | 0x03;
                }
                v
            }
            HomerunVariant::Dynashot => {
                // Default: Coin A 1C/1C (0x03), Normal (0x0C), Payout x1 (0x20), Coin B 1C/1C (0xC0) -> 0xEF
                let mut v = 0xEFu8;
                let diff = match self.config.difficulty {
                    Difficulty::Default
                    | Difficulty::Easiest
                    | Difficulty::Easy
                    | Difficulty::Normal => 0x0C,
                    Difficulty::Hard => 0x08,
                    Difficulty::Hardest => 0x00,
                };
                v = (v & !0x0C) | diff;
                v
            }
            HomerunVariant::Ganjaja => {
                // Default: Coin A 1C/1C (0x01), Coin B 1C/1C (0x02), unknown (0x3C),
                // Demo Sounds On (0x00), Game "Saisho wa Goo" (0x80) -> 0xBF
                0xBF
            }
        }
    }

    fn render_scanline(&mut self, y: u32) {
        if y >= VIS_H {
            return;
        }
        let rgba = self.fb.rgba_mut();
        let row_off = (y as usize) * (VIS_W as usize) * 4;

        // 1. Background 64x64 8x8 tilemap (512x512 wrap) with current scroll and gfx_ctrl bank bit 0
        let wy = (y as i32 + i32::from(self.scrolly)) & 0x1FF;
        let tile_row = (wy >> 3) as usize;
        let py_in_tile = (wy & 7) as usize;
        let tile_bank = usize::from(self.gfx_ctrl & 1) << 11;
        let scrollx = i32::from(self.scrollx);

        for sx in 0..(VIS_W as usize) {
            let wx = (sx as i32 + scrollx) & 0x1FF;
            let tile_col = (wx >> 3) as usize;
            let px_in_tile = (wx & 7) as usize;

            let ti = tile_row * 64 + tile_col;
            let lo = self.videoram[ti];
            let hi = self.videoram[ti | 0x1000];
            let tileno = usize::from(lo) | (usize::from(hi & 0x38) << 5) | tile_bank;
            let palno = usize::from(hi & 0x07);
            let pen = self.tiles_gfx.pixel(tileno, px_in_tile, py_in_tile);
            let col = self.palette_rgb[palno * 4 + usize::from(pen)];
            let dst = row_off + sx * 4;
            rgba[dst..dst + 4].copy_from_slice(&col);
        }

        // 2. Sprites overlapping scanline `y` (drawn in reverse priority order: 63 down to 0)
        let spr_bank = usize::from(self.gfx_ctrl & 3) << 9;
        let iy = y as i32;
        for idx in (0..64usize).rev() {
            let offs = idx * 4;
            let raw_y = self.spriteram[offs];
            if raw_y == 0 {
                continue;
            }
            let sy = i32::from(raw_y) - 16 + 1;
            if sy < 0 || iy < sy || iy >= sy + 16 {
                continue;
            }
            let sx = i32::from(self.spriteram[offs + 3]);
            let attr = self.spriteram[offs + 2];
            let code =
                usize::from(self.spriteram[offs + 1]) | (usize::from(attr & 0x08) << 5) | spr_bank;
            let color = usize::from((attr & 0x07) | 8);
            let flipx = (attr & 0x40) != 0;
            let flipy = (attr & 0x80) != 0;

            let ty = (iy - sy) as usize;
            let src_y = if flipy { 15 - ty } else { ty };
            let tile = self.sprites_gfx.tile(code);
            let tile_row_slice = &tile[src_y * 16..src_y * 16 + 16];
            let pal_base = color * 4;

            // Draw both at `sx` and X-wrapped `sx - 256` (matching MAME `draw_sprites`).
            for base_x in [sx, sx - 256] {
                for tx in 0..16i32 {
                    let px_x = base_x + tx;
                    if !(0..256).contains(&px_x) {
                        continue;
                    }
                    let src_x = if flipx { 15 - tx as usize } else { tx as usize };
                    let pen = tile_row_slice[src_x];
                    if pen != 0 {
                        let col = self.palette_rgb[pal_base + usize::from(pen)];
                        let dst = row_off + (px_x as usize) * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }
    }
}

struct HomerunBus<'a> {
    drv: &'a mut HomerunDriver,
    input: &'a FrameInput,
    last_sync_cycle: u64,
    render_audio: bool,
}

impl HomerunBus<'_> {
    #[inline]
    fn sync_audio(&mut self, at: u64) {
        if at > self.last_sync_cycle {
            let delta = at - self.last_sync_cycle;
            self.last_sync_cycle = at;
            self.drv.ym.step_cpu_cycles(delta, CPU_CLOCK_HZ, self.render_audio);
            self.drv.step_upd7756_cycles(delta, self.render_audio);
        }
    }
}

impl Z80Bus for HomerunBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF => *self.drv.main_rom.get(usize::from(address)).unwrap_or(&0xFF),
            0x4000..=0x7FFF => {
                let bank = usize::from((self.drv.gfx_ctrl >> 5) & 7);
                let off = bank * 0x4000 + usize::from(address - 0x4000);
                *self.drv.main_rom.get(off).unwrap_or(&0xFF)
            }
            0x8000..=0x9FFF => self.drv.videoram[usize::from(address - 0x8000)],
            0xA000..=0xA0FF => self.drv.spriteram[usize::from(address - 0xA000)],
            0xB000..=0xB03F => self.drv.paletteram[usize::from(address - 0xB000)],
            0xC000..=0xDFFF => self.drv.work_ram[usize::from(address - 0xC000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x9FFF => self.drv.videoram[usize::from(address - 0x8000)] = value,
            0xA000..=0xA0FF => self.drv.spriteram[usize::from(address - 0xA000)] = value,
            0xB000..=0xB03F => {
                let idx = usize::from(address - 0xB000);
                self.drv.paletteram[idx] = value;
                self.drv.palette_rgb[idx] = homerun_rgb332(value);
            }
            0xC000..=0xDFFF => self.drv.work_ram[usize::from(address - 0xC000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.sync_audio(at);
        match (port & 0xFF) as u8 {
            0x30..=0x33 => self.drv.read_ppi((port & 3) as u8),
            0x40 => self.drv.read_in0(self.input),
            0x50 => self.drv.read_in2(self.input),
            0x60 => self.drv.read_in1(self.input),
            0x70..=0x71 => {
                let dsw = self.drv.read_dsw(self.input);
                self.drv.ym.chip.set_port_a(dsw);
                self.drv.ym.chip.read_port((port & 1) as u8)
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.sync_audio(at);
        match (port & 0xFF) as u8 {
            0x10 => {
                self.drv.sample = value;
                self.drv.upd7756.write_port(value);
            }
            0x20 => self.drv.write_control(value),
            0x30..=0x33 => self.drv.write_ppi((port & 3) as u8, value),
            0x70..=0x71 => {
                let p = (port & 1) as u8;
                self.drv.ym.chip.write_port(p, value);
                let new_b = self.drv.ym.chip.port_b_out();
                if new_b != self.drv.ym_port_b {
                    self.drv.ym_port_b = new_b;
                    self.drv.gfx_ctrl = new_b;
                }
            }
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.drv.irq_pending
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.drv.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.irq_pending = false;
        0xFF
    }
}

impl ArcadeDriver for HomerunDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z80 @ 5 MHz, YM2203 @ 2.5 MHz, uPD7756 @ 640 kHz, i8255A, 256x240".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.ym.begin_frame();
        self.upd_buf.clear();

        let total_cycles = scale_cycles(BASE_FRAME_CYCLES, self.config.cpu_speed_percent);
        let frame_start = self.cpu.cycles();

        for line in 0..VTOTAL {
            self.scanline = line;

            let fire_irq = if self.variant == HomerunVariant::Ganjaja {
                matches!(line, 50 | 113 | 176 | 240)
            } else {
                line == 240
            };
            if fire_irq {
                self.irq_pending = true;
            }

            let target = frame_start + (total_cycles * u64::from(line + 1)) / u64::from(VTOTAL);
            let sync_start = self.cpu.cycles();
            let mut cpu = self.cpu;
            {
                let mut bus =
                    HomerunBus { drv: self, input, last_sync_cycle: sync_start, render_audio };
                cpu.run(&mut bus, target);
                bus.sync_audio(cpu.cycles());
            }
            self.cpu = cpu;

            if render_video && line < VIS_H {
                self.render_scanline(line);
            }
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ym.buf, DOUBLE);
            self.mixer.mix_resampled_mono(&self.upd_buf, 192);
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.videoram.fill(0);
        self.spriteram.fill(0);
        self.paletteram.fill(0);
        self.work_ram.fill(0);
        self.palette_rgb.fill([0, 0, 0, 0xFF]);
        self.ppi_a = 0;
        self.ppi_b = 0;
        self.ppi_c = 0;
        self.ppi_ctrl = 0x9B;
        self.scrollx = 0;
        self.scrolly = 0;
        self.gfx_ctrl = 0;
        self.ym_port_b = 0;
        self.control = 0;
        self.sample = 0;
        self.irq_pending = false;
        self.scanline = 0;
        self.ym.reset();
        self.upd7756.reset();
        self.upd_clock_accum = 0;
        self.upd_sample_accum = 0;
        self.upd_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
        self.audio_frac = 0;
        self.write_control(0);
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
        io.section(*b"HMRN", 1, |io, _| {
            self.cpu.state(io);
            self.videoram.state(io);
            self.spriteram.state(io);
            self.paletteram.state(io);
            self.work_ram.state(io);
            self.ppi_a.state(io);
            self.ppi_b.state(io);
            self.ppi_c.state(io);
            self.ppi_ctrl.state(io);
            self.scrollx.state(io);
            self.scrolly.state(io);
            self.gfx_ctrl.state(io);
            self.ym_port_b.state(io);
            self.control.state(io);
            self.sample.state(io);
            self.irq_pending.state(io);
            self.scanline.state(io);
            self.ym.state(io);
            self.upd7756.state(io);
            self.upd_clock_accum.state(io);
            self.upd_sample_accum.state(io);
            self.mixer.state(io);
            self.audio_frac.state(io);
        });
        if io.loading() {
            self.rebuild_palette();
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
