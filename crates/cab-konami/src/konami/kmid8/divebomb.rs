//! Konami Kyuukoukabakugekitai - Dive Bomber Squad (`GX840`, 1989 prototype) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/divebomb.cpp`
//!
//! Hardware overview:
//! - CPUs: Triple Zilog Z80 @ 6.0 MHz (`24 MHz / 4`):
//!   - `fgcpu`: foreground tilemap, inputs, 6x SN76489 sound, inter-CPU communication
//!   - `spritecpu`: 2 KiB sprite RAM controller
//!   - `rozcpu`: banked 16 KiB data ROM (`0x8000..=0xBFFF`) and dual `K051316` PSAC controllers
//! - Inter-CPU communication: 4 bidirectional 8-bit command latches raising `/INT` on receipt,
//!   plus shared VBlank `/NMI` to all 3 CPUs
//! - Video: Dual 8bpp Konami `K051316` PSAC ROZ layers (inverted EPROM data), 16x16 4bpp sprites,
//!   32x32 2bpp foreground tilemap, and 12 resistor-weighted color PROMs (`3328` total entries)
//! - Audio: Six TI SN76489 PSGs @ 3.0 MHz (`24 MHz / 8`)
//! - Screen: `256 x 224` visible (`256 x 256` total, `60.0 Hz`, `Rotate270`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{Sn76489Runner, frame_audio_samples, read_pad_with_stick, scale_cycles};
use crate::konami::chips::{GfxBank, K051316, KonamiPalFormat, KonamiPalette, KonamiSurface};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Dive Bomber Squad.
pub const DRIVER_ID: &str = "divebomb";

const XTAL_HZ: u64 = 24_000_000;
const CPU_CLOCK_HZ: u64 = XTAL_HZ / 4; // 6.0 MHz Z80
const SN_CLOCK_HZ: u32 = (XTAL_HZ / 8) as u32; // 3.0 MHz SN76489
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const REFRESH_HZ: f64 = 60.0;
const SLICES_PER_FRAME: usize = 500;
const CYCLES_PER_SLICE: u64 = CPU_CLOCK_HZ / (60 * SLICES_PER_FRAME as u64);

#[derive(Clone, Copy, Default)]
struct CommLatch {
    data: u8,
    pending: bool,
}

impl CommLatch {
    fn reset(&mut self) {
        self.data = 0;
        self.pending = false;
    }

    fn write(&mut self, val: u8) {
        self.data = val;
        self.pending = true;
    }

    fn read(&mut self) -> u8 {
        self.pending = false;
        self.data
    }
}

impl Stateful for CommLatch {
    fn state(&mut self, io: &mut StateIo) {
        self.data.state(io);
        self.pending.state(io);
    }
}

fn decode_prom_bank(palette: &mut KonamiPalette, rgn: &[u8], size: usize, base: usize, inv: bool) {
    // 4-bit resistor DAC weights: 2000, 1000, 470, 220 ohms.
    const RESISTANCES: [f64; 4] = [2000.0, 1000.0, 470.0, 220.0];
    let inv_sum: f64 = RESISTANCES.iter().map(|&r| 1.0 / r).sum();
    let weights: [f64; 4] = [
        (1.0 / RESISTANCES[0]) * (255.0 / inv_sum),
        (1.0 / RESISTANCES[1]) * (255.0 / inv_sum),
        (1.0 / RESISTANCES[2]) * (255.0 / inv_sum),
        (1.0 / RESISTANCES[3]) * (255.0 / inv_sum),
    ];

    let combine = |nibble: u8| -> u8 {
        let mut sum = 0.0;
        for (bit, &w) in weights.iter().enumerate() {
            if (nibble & (1 << bit)) != 0 {
                sum += w;
            }
        }
        (sum + 0.5).clamp(0.0, 255.0) as u8
    };

    for i in 0..size {
        let b = combine(rgn.get(i).copied().unwrap_or(0) & 0x0F);
        let g = combine(rgn.get(i + size).copied().unwrap_or(0) & 0x0F);
        let r = combine(rgn.get(i + size * 2).copied().unwrap_or(0) & 0x0F);
        let dst = if inv { base + (i ^ 0xFF) } else { base + i };
        if dst < palette.rgba.len() {
            palette.rgba[dst] = [r, g, b, 0xFF];
        }
    }
}

fn decode_fg_tiles_2bpp(rom: &[u8]) -> GfxBank {
    let planes = [8, 0];
    let x_off = [0, 1, 2, 3, 4, 5, 6, 7];
    let y_off = [0, 16, 32, 48, 64, 80, 96, 112];
    GfxBank::decode_layout(rom, 8, 8, &planes, &x_off, &y_off, 16 * 8)
}

fn decode_sprites_16x16_4bpp(rom: &[u8]) -> GfxBank {
    let planes = [24, 16, 8, 0];
    let x_off = [0, 1, 2, 3, 4, 5, 6, 7, 32, 33, 34, 35, 36, 37, 38, 39];
    let mut y_off = [0usize; 16];
    for (i, slot) in y_off.iter_mut().enumerate() {
        *slot = i * 64;
    }
    GfxBank::decode_layout(rom, 16, 16, &planes, &x_off, &y_off, 128 * 8)
}

fn decode_inverted_k051316_8bpp(rom: &[u8]) -> GfxBank {
    let inverted: Vec<u8> = rom.iter().map(|&b| !b).collect();
    GfxBank::decode_k051316(&inverted, 8)
}

struct BoardState {
    fg_rom: Vec<u8>,
    spr_rom: Vec<u8>,
    roz_rom: Vec<u8>,
    roz_data_rom: Vec<u8>,
    fg_ram: [u8; 0x2000],
    fg_vram: [u8; 0x800],
    spr_ram: [u8; 0x2000],
    sprite_ram: [u8; 0x800],
    roz_ram: [u8; 0x2000],
    k051316: [K051316; 2],
    sn: [Sn76489Runner; 6],
    fg2spr: CommLatch,
    spr2fg: CommLatch,
    fg2roz: CommLatch,
    roz2fg: CommLatch,
    roz_bank: u8,
    roz_pal: u8,
    roz_enable: [bool; 2],
    fg_frame_start_cycle: u64,
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn player_port(&self, player: usize) -> u8 {
        let pad = read_pad_with_stick(&self.input, player);
        let mut val = 0xFFu8;
        if pad.has(ArcadePad::UP) {
            val &= !0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            val &= !0x02;
        }
        if pad.has(ArcadePad::DOWN) {
            val &= !0x04;
        }
        if pad.has(ArcadePad::LEFT) {
            val &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            val &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            val &= !0x40;
        }
        if pad.has(ArcadePad::BTN3) {
            val &= !0x80;
        }
        val
    }

    fn system_port(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut val = 0xFFu8;
        if p1.has(ArcadePad::COIN) || p2.has(ArcadePad::COIN) {
            val &= !0x08;
        }
        val
    }

    fn dsw1_r(&self) -> u8 {
        // First 4 bits low enables free play per MAME divebomb.cpp.
        if self.config.free_play { 0xF0 } else { 0xFF }
    }

    fn dsw2_r(&self) -> u8 {
        // Default: 5 lives (0x02), Upright (0x00).
        0x02
    }

    fn comm_flags_r(&self) -> u8 {
        let mut res = 0u8;
        if self.roz2fg.pending {
            res |= 1;
        }
        if self.spr2fg.pending {
            res |= 2;
        }
        res
    }
}

struct FgBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for FgBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.fg_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.st.fg_vram[usize::from(address - 0xC000)],
            0xE000..=0xFFFF => self.st.fg_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC7FF => self.st.fg_vram[usize::from(address - 0xC000)] = value,
            0xE000..=0xFFFF => self.st.fg_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x10 => self.st.roz2fg.read(),
            0x20 => self.st.spr2fg.read(),
            0x30 => self.st.player_port(0),
            0x31 => self.st.player_port(1),
            0x32 => self.st.dsw1_r(),
            0x33 => self.st.dsw2_r(),
            0x34 | 0x35 => 0xFF,
            0x36 => self.st.system_port(),
            0x37 => self.st.comm_flags_r(),
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match p {
            0x00..=0x05 => {
                let offset_cycles = at.saturating_sub(self.st.fg_frame_start_cycle);
                let max_sn_offset = u64::from(SN_CLOCK_HZ) / 60;
                let sn_offset = (offset_cycles / 2).min(max_sn_offset);
                self.st.sn[usize::from(p)].write(value, sn_offset);
            }
            0x10 => self.st.fg2roz.write(value),
            0x20 => self.st.fg2spr.write(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.spr2fg.pending || self.st.roz2fg.pending
    }
}

struct SpriteBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for SpriteBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.spr_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0xC000..=0xC7FF => self.st.sprite_ram[usize::from(address - 0xC000)],
            0xE000..=0xFFFF => self.st.spr_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC7FF => self.st.sprite_ram[usize::from(address - 0xC000)] = value,
            0xC800..=0xDFFF => {}
            0xE000..=0xFFFF => self.st.spr_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x80 { self.st.fg2spr.read() } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => {}
            0x80 => self.st.spr2fg.write(value),
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.fg2spr.pending
    }
}

struct RozBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for RozBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.roz_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let idx =
                    usize::from(self.st.roz_bank & 0x0F) * 0x4000 + usize::from(address - 0x8000);
                self.st.roz_data_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0xC000..=0xC7FF => self.st.k051316[0].read(usize::from(address - 0xC000)),
            0xD000..=0xD7FF => self.st.k051316[1].read(usize::from(address - 0xD000)),
            0xE000..=0xFFFF => self.st.roz_ram[usize::from(address - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0xC000..=0xC7FF => self.st.k051316[0].write(usize::from(address - 0xC000), value),
            0xD000..=0xD7FF => self.st.k051316[1].write(usize::from(address - 0xD000), value),
            0xE000..=0xFFFF => self.st.roz_ram[usize::from(address - 0xE000)] = value,
            _ => {}
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x40 { self.st.fg2roz.read() } else { 0xFF }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00 => {
                // Reverse bits 4..7 into bits 3..0 (matches MAME bitswap<8>(data, 4,5,6,7,...) >> 4).
                self.st.roz_bank = ((value & 0x10) >> 1)
                    | ((value & 0x20) >> 3)
                    | ((value & 0x40) >> 5)
                    | ((value & 0x80) >> 7);
            }
            0x10 => self.st.k051316[1].wrap = (value & 1) == 0,
            0x12 => self.st.roz_enable[0] = (value & 1) == 0,
            0x13 => self.st.roz_enable[1] = (value & 1) == 0,
            0x14 => self.st.k051316[0].wrap = (value & 1) == 0,
            0x20..=0x2F => self.st.k051316[0].ctrl_w(usize::from((port & 0xFF) - 0x20), value),
            0x30..=0x3F => self.st.k051316[1].ctrl_w(usize::from((port & 0xFF) - 0x30), value),
            0x40 => self.st.roz2fg.write(value),
            0x50 => self.st.roz_pal = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        self.st.fg2roz.pending
    }
}

struct DivebombDriver {
    desc: &'static RomSetDesc,
    fg_cpu: Z80Cpu,
    spr_cpu: Z80Cpu,
    roz_cpu: Z80Cpu,
    st: BoardState,
    fg_gfx: GfxBank,
    spr_gfx: GfxBank,
    roz_gfx: [GfxBank; 2],
    palette: KonamiPalette,
    surface: KonamiSurface,
    mixer: AudioMixer,
}

impl DivebombDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let fg_rom = rom_set.require_region("fgcpu")?.to_vec();
        let spr_rom = rom_set.require_region("spritecpu")?.to_vec();
        let roz_rom = rom_set.require_region("rozcpu")?.to_vec();
        let roz_data_rom = rom_set.require_region("rozcpudata")?.to_vec();
        let fgrom_data = rom_set.require_region("fgrom")?;
        let sprites_data = rom_set.require_region("sprites")?;
        let k1_data = rom_set.require_region("k051316_1")?;
        let k2_data = rom_set.require_region("k051316_2")?;
        let fg_proms = rom_set.require_region("fg_proms")?;
        let k1_proms = rom_set.require_region("k051316_1_pr")?;
        let k2_proms = rom_set.require_region("k051316_2_pr")?;
        let spr_proms = rom_set.require_region("spr_proms")?;

        let fg_gfx = decode_fg_tiles_2bpp(fgrom_data);
        let spr_gfx = decode_sprites_16x16_4bpp(sprites_data);
        let roz_gfx =
            [decode_inverted_k051316_8bpp(k1_data), decode_inverted_k051316_8bpp(k2_data)];

        let mut palette = KonamiPalette::new(0xD00, KonamiPalFormat::Xbgr555Be);
        decode_prom_bank(&mut palette, k1_proms, 0x400, 0x000, true);
        decode_prom_bank(&mut palette, k2_proms, 0x400, 0x400, true);
        decode_prom_bank(&mut palette, fg_proms, 0x400, 0x800, false);
        decode_prom_bank(&mut palette, spr_proms, 0x100, 0xC00, false);

        let st = BoardState {
            fg_rom,
            spr_rom,
            roz_rom,
            roz_data_rom,
            fg_ram: [0; 0x2000],
            fg_vram: [0; 0x800],
            spr_ram: [0; 0x2000],
            sprite_ram: [0; 0x800],
            roz_ram: [0; 0x2000],
            k051316: [K051316::new(8, 8, -16), K051316::new(8, 8, -16)],
            sn: std::array::from_fn(|_| Sn76489Runner::new(SN_CLOCK_HZ)),
            fg2spr: CommLatch::default(),
            spr2fg: CommLatch::default(),
            fg2roz: CommLatch::default(),
            roz2fg: CommLatch::default(),
            roz_bank: 0,
            roz_pal: 0,
            roz_enable: [false; 2],
            fg_frame_start_cycle: 0,
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            fg_cpu: crate::z80::power_on(),
            spr_cpu: crate::z80::power_on(),
            roz_cpu: crate::z80::power_on(),
            st,
            fg_gfx,
            spr_gfx,
            roz_gfx,
            palette,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        };
        drv.reset();
        Ok(drv)
    }

    fn draw_sprites(&mut self) {
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        for entry in self.st.sprite_ram.as_chunks::<4>().0 {
            let sx = i32::from(entry[0]);
            let attr = entry[1];
            let code = usize::from(entry[2]) + (usize::from(attr & 0x0F) << 8);
            let sy = i32::from(entry[3]);
            let color = usize::from(attr >> 4);
            let tile = self.spr_gfx.tile(code);
            if tile.len() < 256 {
                continue;
            }
            let pal_base = 0xC00 + color * 16;

            for base_y in [sy, sy - 256] {
                for py in 0..16 {
                    let dst_y = base_y + py as i32;
                    if dst_y < 0 || dst_y >= h {
                        continue;
                    }
                    for px in 0..16 {
                        let dst_x = sx + px as i32;
                        if dst_x < 0 || dst_x >= w {
                            continue;
                        }
                        let pen = tile[py * 16 + px];
                        if pen == 0 {
                            continue;
                        }
                        let rgba = self.palette.get(pal_base + usize::from(pen));
                        self.surface.put_sprite_pixel(
                            dst_x as usize,
                            dst_y as usize,
                            rgba,
                            0,
                            false,
                        );
                    }
                }
            }
        }
    }

    fn draw_fg_tilemap(&mut self) {
        let w = SCREEN_W as i32;
        let h = SCREEN_H as i32;
        for sy in 0..h {
            let map_y = (sy + 16) & 0xFF;
            let row = ((map_y >> 3) & 0x1F) as usize;
            let py = (map_y & 7) as usize;
            for sx in 0..w {
                let col = ((sx >> 3) & 0x1F) as usize;
                let idx = row * 32 + col;
                let attr = self.st.fg_vram[idx + 0x400];
                let code = usize::from(self.st.fg_vram[idx]) | (usize::from(attr & 0x03) << 8);
                let color = usize::from(attr >> 4);
                let tile = self.fg_gfx.tile(code);
                if tile.len() < 64 {
                    continue;
                }
                let px = (sx & 7) as usize;
                let pen = tile[py * 8 + px];
                if pen == 0 {
                    continue;
                }
                let rgba = self.palette.get(0x800 + color * 4 + usize::from(pen));
                self.surface.put_tile_pixel(sx as usize, sy as usize, rgba, 0, 0xFF);
            }
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        let roz_pal = self.st.roz_pal;
        if self.st.roz_enable[1] {
            let pal_base = (4 + usize::from(roz_pal & 3)) * 256;
            self.st.k051316[1].zoom_draw(
                &mut self.surface,
                &self.roz_gfx[1],
                &self.palette,
                false,
                0,
                0xFF,
                |raw_code, raw_color| {
                    let code = raw_code | (usize::from(raw_color & 0x03) << 8);
                    (code, pal_base)
                },
            );
        }
        if self.st.roz_enable[0] {
            let pal_base = usize::from((roz_pal >> 4) & 3) * 256;
            self.st.k051316[0].zoom_draw(
                &mut self.surface,
                &self.roz_gfx[0],
                &self.palette,
                false,
                0,
                0xFF,
                |raw_code, raw_color| {
                    let code = raw_code | (usize::from(raw_color & 0x03) << 8);
                    (code, pal_base)
                },
            );
        }
        self.draw_sprites();
        self.draw_fg_tilemap();
    }
}

impl ArcadeDriver for DivebombDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX840: 3x Z80 @ 6 MHz, 2x K051316 PSAC ROZ, 6x SN76489".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.fg_frame_start_cycle = self.fg_cpu.cycles();

        let slice_cycles = scale_cycles(CYCLES_PER_SLICE, self.st.config.cpu_speed_percent);

        for slice in 0..SLICES_PER_FRAME {
            if slice == 437 {
                self.fg_cpu.nmi();
                self.spr_cpu.nmi();
                self.roz_cpu.nmi();
            }

            let fg_target = self.fg_cpu.cycles().saturating_add(slice_cycles);
            {
                let mut bus = FgBus { st: &mut self.st };
                self.fg_cpu.run(&mut bus, fg_target);
            }

            let spr_target = self.spr_cpu.cycles().saturating_add(CYCLES_PER_SLICE);
            {
                let mut bus = SpriteBus { st: &mut self.st };
                self.spr_cpu.run(&mut bus, spr_target);
            }

            let roz_target = self.roz_cpu.cycles().saturating_add(CYCLES_PER_SLICE);
            {
                let mut bus = RozBus { st: &mut self.st };
                self.roz_cpu.run(&mut bus, roz_target);
            }
        }

        if render_video {
            self.render_video();
        }
        for sn in &mut self.st.sn {
            sn.finish_frame(REFRESH_HZ, &mut self.mixer, 44, render_audio);
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.fg_ram.fill(0);
        self.st.fg_vram.fill(0);
        self.st.spr_ram.fill(0);
        self.st.sprite_ram.fill(0);
        self.st.roz_ram.fill(0);
        self.st.k051316[0].reset();
        self.st.k051316[1].reset();
        for sn in &mut self.st.sn {
            sn.reset();
        }
        self.st.fg2spr.reset();
        self.st.spr2fg.reset();
        self.st.fg2roz.reset();
        self.st.roz2fg.reset();
        self.st.roz_bank = 0;
        self.st.roz_pal = 0;
        self.st.roz_enable = [false; 2];
        self.st.fg_frame_start_cycle = 0;
        self.mixer.reset();
        self.fg_cpu.reset();
        self.spr_cpu.reset();
        self.roz_cpu.reset();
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
        io.section(*b"DVBM", 1, |io, _| {
            self.fg_cpu.state(io);
            self.spr_cpu.state(io);
            self.roz_cpu.state(io);
            io.bytes(&mut self.st.fg_ram);
            io.bytes(&mut self.st.fg_vram);
            io.bytes(&mut self.st.spr_ram);
            io.bytes(&mut self.st.sprite_ram);
            io.bytes(&mut self.st.roz_ram);
            self.st.k051316[0].state(io);
            self.st.k051316[1].state(io);
            for sn in &mut self.st.sn {
                sn.state(io);
            }
            self.st.fg2spr.state(io);
            self.st.spr2fg.state(io);
            self.st.fg2roz.state(io);
            self.st.roz2fg.state(io);
            self.st.roz_bank.state(io);
            self.st.roz_pal.state(io);
            self.st.roz_enable[0].state(io);
            self.st.roz_enable[1].state(io);
            self.st.fg_frame_start_cycle.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.fg_ram)
    }
}

/// Instantiates a Dive Bomber Squad board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DivebombDriver::new(rom_set, config)?))
}
