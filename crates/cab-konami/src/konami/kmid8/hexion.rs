//! Konami Hexion (`GX122`, 1992) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/hexion.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - Main CPU: Zilog Z80 @ 6.0 MHz (`24 MHz / 4`), 16 x 8 KiB banked ROM (`0x8000..=0x9FFF`)
//! - Timing/IRQ: Konami `K053252` CCU (scanline 256 IRQ1 -> Z80 `/INT`, `INT-TIME` IRQ2 -> Z80 `/NMI`)
//! - Protection/Blitter: Konami `K052591` PMC VRAM fill/clear command emulation
//! - Video: Dual 64x32 4bpp tilemaps (`512 x 256`), 256-entry RGB444 color PROMs (`122a04/03/02`)
//! - Audio:
//!   - `hexion`: OKI MSM6295 (`1.056 MHz`, Pin 7 high) + Konami `K051649` SCC (`3.0 MHz`)
//!   - `hexionb`: Dual OKI MSM6295 (`1.056 MHz`, Pin 7 high on OKI1, Pin 7 low on OKI2)
//! - Screen: `512 x 256` visible (`512 x 288` total, `60.0 Hz`, `Horizontal`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K051649, MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    K051649Runner, frame_audio_samples, pal4bit, read_pad_with_stick, scale_cycles,
};
use crate::konami::chips::{GfxBank, K053252, KonamiSurface};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Hexion.
pub const DRIVER_ID: &str = "hexion";

const XTAL_HZ: u64 = 24_000_000;
const CPU_CLOCK_HZ: u64 = XTAL_HZ / 4; // 6.0 MHz Z80
const SCC_CLOCK_HZ: u32 = (XTAL_HZ / 8) as u32; // 3.0 MHz K051649
const OKI_CLOCK_HZ: u32 = 1_056_000;
const SCREEN_W: u32 = 512;
const SCREEN_H: u32 = 256;
const TOTAL_LINES: usize = 288;
const VBLANK_LINE: usize = 256;
const REFRESH_HZ: f64 = 60.0;

#[derive(Clone)]
struct OkiRunner {
    chip: Oki6295,
    frac: f64,
    buf: Vec<i16>,
}

impl OkiRunner {
    fn new(pin7_high: bool) -> Self {
        Self { chip: Oki6295::new(pin7_high), frac: 0.0, buf: Vec::with_capacity(512) }
    }

    fn reset(&mut self) {
        self.chip.reset();
        self.frac = 0.0;
        self.buf.clear();
    }

    fn begin_frame(&mut self) {
        self.buf.clear();
    }

    fn advance(&mut self, elapsed_clocks: f64, rom: &[u8], render_audio: bool) {
        let step_clocks = f64::from(self.chip.clocks_per_sample());
        self.frac += elapsed_clocks;
        let n = (self.frac / step_clocks) as u32;
        if n == 0 {
            return;
        }
        self.frac -= f64::from(n) * step_clocks;
        for _ in 0..n {
            let s = self.chip.step_sample(rom);
            if render_audio {
                self.buf.push(s);
            }
        }
    }

    fn mix_into(&self, mixer: &mut AudioMixer, gain_q8: i32) {
        if !self.buf.is_empty() {
            mixer.mix_resampled_mono(&self.buf, gain_q8);
        }
    }
}

impl Stateful for OkiRunner {
    fn state(&mut self, io: &mut StateIo) {
        self.chip.state(io);
        self.frac.state(io);
    }
}

fn decode_hexion_tiles(rom: &[u8]) -> GfxBank {
    let half = rom.len() / 2;
    let count = half / 16;
    let mut pixels = vec![0u8; count * 64];
    for c in 0..count {
        let base_lo = c * 16;
        let base_hi = half + base_lo;
        let dst = &mut pixels[c * 64..(c + 1) * 64];
        for y in 0..8 {
            let b_lo0 = rom.get(base_lo + y * 2).copied().unwrap_or(0);
            let b_lo1 = rom.get(base_lo + y * 2 + 1).copied().unwrap_or(0);
            let b_hi0 = rom.get(base_hi + y * 2).copied().unwrap_or(0);
            let b_hi1 = rom.get(base_hi + y * 2 + 1).copied().unwrap_or(0);
            let row = y * 8;
            dst[row] = b_hi0 >> 4;
            dst[row + 1] = b_hi0 & 0x0F;
            dst[row + 2] = b_lo0 >> 4;
            dst[row + 3] = b_lo0 & 0x0F;
            dst[row + 4] = b_hi1 >> 4;
            dst[row + 5] = b_hi1 & 0x0F;
            dst[row + 6] = b_lo1 >> 4;
            dst[row + 7] = b_lo1 & 0x0F;
        }
    }
    GfxBank { width: 8, height: 8, count, granularity: 16, pixels }
}

fn decode_rgb444_proms(proms: &[u8]) -> [[u8; 4]; 256] {
    let mut out = [[0, 0, 0, 0xFF]; 256];
    for (i, slot) in out.iter_mut().enumerate() {
        let r = pal4bit(proms.get(i).copied().unwrap_or(0));
        let g = pal4bit(proms.get(0x100 + i).copied().unwrap_or(0));
        let b = pal4bit(proms.get(0x200 + i).copied().unwrap_or(0));
        *slot = [r, g, b, 0xFF];
    }
    out
}

struct BoardState {
    is_bootleg: bool,
    main_rom: Vec<u8>,
    tiles_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    work_ram: [u8; 0x2000],
    vram: [[u8; 0x2000]; 2],
    pmcram: [u8; 0x800],
    k053252: K053252,
    scc: K051649Runner,
    oki1: OkiRunner,
    oki2: OkiRunner,
    rom_bank: u8,
    bankctrl: u8,
    rambank: u8,
    pmcbank: u8,
    gfxrom_select: u8,
    flipscreen: bool,
    irq_line: bool,
    nmi_line: bool,
    ccu_int_time_count: i16,
    current_scanline: i32,
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn dsw1_r(&self) -> u8 {
        if self.config.free_play { 0x00 } else { 0xFF }
    }

    fn dsw2_r(&self) -> u8 {
        // Bits 0..3 unused (0x0F), Bits 4..6 difficulty (0x70 easiest .. 0x00 hardest), Bit 7 demo sounds on (0x00).
        let diff = match self.config.difficulty {
            Difficulty::Easiest => 0x70,
            Difficulty::Easy => 0x50,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        0x0F | diff
    }

    fn dsw3_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let mut val = 0xFFu8;
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            val &= !0x04;
        }
        val
    }

    fn player_r(&self, player: usize) -> u8 {
        let pad = read_pad_with_stick(&self.input, player);
        let mut val = 0xFFu8;
        if pad.has(ArcadePad::LEFT) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            val &= !0x02;
        }
        if pad.has(ArcadePad::UP) {
            val &= !0x04;
        }
        if pad.has(ArcadePad::DOWN) {
            val &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            val &= !0x80;
        }
        val
    }

    fn system_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        // Bit 3 = K052591 busy (active-high, must read 0 when ready).
        let mut val = 0xF7u8;
        if p1.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            val &= !0x04;
        }
        val
    }

    fn bankedram_r(&self, offset: usize) -> u8 {
        if self.gfxrom_select != 0 && offset < 0x1000 {
            let idx = (usize::from(self.gfxrom_select & 0x7F) << 12) + offset;
            self.tiles_rom.get(idx).copied().unwrap_or(0)
        } else if self.bankctrl == 0 {
            self.vram[usize::from(self.rambank & 1)][offset]
        } else if self.bankctrl == 2 && offset < 0x800 {
            self.pmcram[offset]
        } else {
            0
        }
    }

    fn bankedram_w(&mut self, offset: usize, data: u8) {
        if self.bankctrl == 3 && offset == 0 && (data & 0xFE) == 0 {
            self.rambank = data & 1;
        } else if self.bankctrl == 0 && self.pmcbank != 0 {
            self.vram[usize::from(self.rambank & 1)][offset] = data;
        } else if self.bankctrl == 2 && offset < 0x800 && self.pmcbank != 0 {
            self.pmcram[offset] = data;
        }
    }

    fn bankswitch_w(&mut self, data: u8) {
        self.rom_bank = data & 0x0F;
        if (data & 0x40) != 0 {
            let command = self.pmcram[0];
            if command <= 1 {
                self.vram[usize::from(command)].fill(self.pmcram[1]);
            } else {
                let bank = usize::from(self.pmcram[4] & 1);
                let offset = usize::from(u16::from_le_bytes([self.pmcram[2], self.pmcram[3]]));
                for i in 0..16 {
                    self.vram[bank][(offset + i) & 0x1FFF] = 0;
                }
            }
        }
        self.pmcbank = (data >> 7) & 1;
    }
}

struct MainBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.main_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => {
                let idx =
                    usize::from(self.st.rom_bank & 0x0F) * 0x2000 + usize::from(address - 0x8000);
                self.st.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xA000..=0xBFFF => self.st.work_ram[usize::from(address - 0xA000)],
            0xC000..=0xDFFE => self.st.bankedram_r(usize::from(address - 0xC000)),
            0xE000 => 0,
            0xE800..=0xE8FF => {
                if self.st.is_bootleg {
                    0
                } else {
                    self.st.scc.chip.read((address & 0xFF) as u8)
                }
            }
            0xF000..=0xF00F => {
                self.st.k053252.read(usize::from(address - 0xF000), self.st.current_scanline)
            }
            0xF200 => self.st.oki1.chip.read_status(),
            0xF400 => self.st.dsw1_r(),
            0xF401 => self.st.dsw2_r(),
            0xF402 => self.st.player_r(0),
            0xF403 => self.st.player_r(1),
            0xF440 => self.st.dsw3_r(),
            0xF441 => self.st.system_r(),
            0xF540 => 0xFF, // Watchdog reset read.
            0xF5C0 if self.st.is_bootleg => self.st.oki2.chip.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xA000..=0xBFFF => self.st.work_ram[usize::from(address - 0xA000)] = value,
            0xC000..=0xDFFE => self.st.bankedram_w(usize::from(address - 0xC000), value),
            0xDFFF => self.st.bankctrl = value,
            0xE000 => {}
            0xE800..=0xE8FF => {
                if !self.st.is_bootleg {
                    self.st.scc.chip.write((address & 0xFF) as u8, value);
                }
            }
            0xF000..=0xF00F => {
                self.st.k053252.write(usize::from(address - 0xF000), value);
                if self.st.k053252.take_int1_ack() {
                    self.st.irq_line = false;
                }
                if self.st.k053252.take_int2_ack() {
                    self.st.nmi_line = false;
                }
            }
            0xF200 => {
                self.st.oki1.chip.write(value, &self.st.oki1_rom);
            }
            0xF480 => self.st.bankswitch_w(value),
            0xF4C0 => {
                self.st.flipscreen = (value & 0x20) != 0;
            }
            0xF500 => {
                self.st.gfxrom_select = value;
            }
            0xF5C0 if self.st.is_bootleg => {
                self.st.oki2.chip.write(value, &self.st.oki2_rom);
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
        self.st.irq_line
    }
}

struct HexionDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    st: BoardState,
    tile_gfx: GfxBank,
    palette_rgba: [[u8; 4]; 256],
    surface: KonamiSurface,
    mixer: AudioMixer,
    cycle_frac: f64,
}

impl HexionDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?.to_vec();
        let oki1_rom = rom_set.require_region("oki")?.to_vec();
        let proms = rom_set.require_region("proms")?;
        let is_bootleg = rom_set.desc.shortname == "hexionb";
        let oki2_rom =
            if is_bootleg { rom_set.require_region("oki2")?.to_vec() } else { Vec::new() };

        let tile_gfx = decode_hexion_tiles(&tiles_rom);
        let palette_rgba = decode_rgb444_proms(proms);

        let st = BoardState {
            is_bootleg,
            main_rom,
            tiles_rom,
            oki1_rom,
            oki2_rom,
            work_ram: [0; 0x2000],
            vram: [[0; 0x2000]; 2],
            pmcram: [0; 0x800],
            k053252: K053252::new(),
            scc: K051649Runner::new(SCC_CLOCK_HZ),
            oki1: OkiRunner::new(true),
            oki2: OkiRunner::new(false),
            rom_bank: 0,
            bankctrl: 0,
            rambank: 0,
            pmcbank: 0,
            gfxrom_select: 0,
            flipscreen: false,
            irq_line: false,
            nmi_line: false,
            ccu_int_time_count: 0,
            current_scanline: 0,
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            cpu: crate::z80::power_on(),
            st,
            tile_gfx,
            palette_rgba,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            cycle_frac: 0.0,
        };
        drv.reset();
        Ok(drv)
    }

    fn draw_tilemap(&mut self, layer: usize, scroll_x: i32, scroll_y: i32, opaque: bool) {
        let flip = self.st.flipscreen;
        let vram = &self.st.vram[layer];
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;

        for sy in 0..h {
            let vy = if flip { h - 1 - sy } else { sy };
            let map_y = vy.wrapping_add(scroll_y) & 0xFF;
            let row = ((map_y >> 3) & 0x1F) as usize;
            let py = (map_y & 7) as usize;

            for sx in 0..w {
                let vx = if flip { w - 1 - sx } else { sx };
                let map_x = vx.wrapping_add(scroll_x) & 0x1FF;
                let col = ((map_x >> 3) & 0x3F) as usize;
                let tile_off = (row * 64 + col) * 4;
                let code =
                    usize::from(vram[tile_off]) | (usize::from(vram[tile_off + 1] & 0x3F) << 8);
                let color = usize::from(vram[tile_off + 2] & 0x0F);
                let tile = self.tile_gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let px = (map_x & 7) as usize;
                let pen = tile[py * 8 + px];
                if pen == 0 && !opaque {
                    continue;
                }
                let rgba = self.palette_rgba[(color * 16 + usize::from(pen)) & 0xFF];
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        self.draw_tilemap(1, -4, 4, true);
        self.draw_tilemap(0, 0, 0, false);
    }
}

impl ArcadeDriver for HexionDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.st.is_bootleg {
            "Konami GX122 (bootleg): Z80 @ 6 MHz, K053252 CCU, 2x OKI MSM6295".to_string()
        } else {
            "Konami GX122: Z80 @ 6 MHz, K053252 CCU, K051649 SCC + OKI MSM6295".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.scc.begin_frame();
        self.st.oki1.begin_frame();
        self.st.oki2.begin_frame();

        let total_cpu_cycles =
            scale_cycles(CPU_CLOCK_HZ / 60, self.st.config.cpu_speed_percent) as f64;
        let cycles_per_line = total_cpu_cycles / TOTAL_LINES as f64;
        let scc_clocks_per_line = f64::from(SCC_CLOCK_HZ) / (REFRESH_HZ * TOTAL_LINES as f64);
        let oki_clocks_per_line = f64::from(OKI_CLOCK_HZ) / (REFRESH_HZ * TOTAL_LINES as f64);

        for line in 0..TOTAL_LINES {
            self.st.current_scanline = line as i32;
            self.cycle_frac += cycles_per_line;
            let step_cycles = self.cycle_frac as u64;
            self.cycle_frac -= step_cycles as f64;
            let target = self.cpu.cycles().saturating_add(step_cycles);
            {
                let mut bus = MainBus { st: &mut self.st };
                self.cpu.run(&mut bus, target);
            }

            if line == VBLANK_LINE {
                self.st.irq_line = true;
            }
            if self.st.k053252.int_time != 0 {
                self.st.ccu_int_time_count = self.st.ccu_int_time_count.wrapping_sub(1);
                if self.st.ccu_int_time_count <= 0 {
                    if !self.st.nmi_line {
                        self.st.nmi_line = true;
                        self.cpu.nmi();
                    }
                    self.st.ccu_int_time_count = i16::from(self.st.k053252.int_time);
                }
            }

            self.st.oki1.advance(oki_clocks_per_line, &self.st.oki1_rom, render_audio);
            if self.st.is_bootleg {
                self.st.oki2.advance(oki_clocks_per_line, &self.st.oki2_rom, render_audio);
            } else {
                self.st.scc.advance(scc_clocks_per_line, render_audio);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.oki1.mix_into(&mut self.mixer, route(0.50, MSM6295));
            if self.st.is_bootleg {
                self.st.oki2.mix_into(&mut self.mixer, route(0.50, MSM6295));
            } else {
                self.st.scc.mix_into(&mut self.mixer, route(0.50, K051649));
            }
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        for bank in &mut self.st.vram {
            bank.fill(0);
        }
        self.st.pmcram.fill(0);
        self.st.k053252.reset();
        self.st.scc.reset();
        self.st.oki1.reset();
        self.st.oki2.reset();
        self.st.rom_bank = 0;
        self.st.bankctrl = 0;
        self.st.rambank = 0;
        self.st.pmcbank = 0;
        self.st.gfxrom_select = 0;
        self.st.flipscreen = false;
        self.st.irq_line = false;
        self.st.nmi_line = false;
        self.st.ccu_int_time_count = 0;
        self.st.current_scanline = 0;
        self.cycle_frac = 0.0;
        self.mixer.reset();
        self.cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.st.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HEXN", 1, |io, _| {
            self.cpu.state(io);
            io.bytes(&mut self.st.work_ram);
            for bank in &mut self.st.vram {
                io.bytes(bank);
            }
            io.bytes(&mut self.st.pmcram);
            self.st.k053252.state(io);
            self.st.scc.state(io);
            self.st.oki1.state(io);
            self.st.oki2.state(io);
            self.st.rom_bank.state(io);
            self.st.bankctrl.state(io);
            self.st.rambank.state(io);
            self.st.pmcbank.state(io);
            self.st.gfxrom_select.state(io);
            self.st.flipscreen.state(io);
            self.st.irq_line.state(io);
            self.st.nmi_line.state(io);
            self.st.ccu_int_time_count.state(io);
            self.st.current_scanline.state(io);
            self.cycle_frac.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }
}

/// Instantiates a Hexion board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HexionDriver::new(rom_set, config)?))
}
