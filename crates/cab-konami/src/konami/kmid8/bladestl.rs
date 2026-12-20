//! Konami Blades of Steel (`GX797`, 1987) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/bladestl.cpp`
//! - `src/mame/konami/k007342.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - Main CPU: Hitachi HD6309E @ 3.0 MHz (`24 MHz / 8`), VBlank FIRQ + `K051733` NMI timer
//! - Sound CPU: Motorola MC6809E @ 1.5 MHz (`24 MHz / 16`), soundlatch IRQ with explicit acknowledge
//! - Video: Konami `K007342` dual 64x32 tilemap + `K007420` 64-sprite zooming generator,
//!   48-entry big-endian `xBGR555` palette RAM with 256-byte sprite lookup PROM
//! - Protection: Konami `K051733` divider / sqrt / LFSR / octant collision / NMI timer ASIC
//! - Audio: Yamaha YM2203 (OPN + SSG) @ 3.0 MHz + NEC uPD7759 ADPCM @ 640 kHz (6 x 128 KiB banks)
//! - Screen: `256 x 224` visible (`384 x 264` raster, `59.185606 Hz`, `Rotate90`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{UPD7759, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu, cc as hd6309_cc};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_state::{StateIo, Stateful};
use forge_upd7759::Mode as Upd7759Mode;

use super::common::{
    Upd7759Runner, Ym2203Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::konami::chips::{
    GfxBank, K007342, K007420, K051733, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Blades of Steel.
pub const DRIVER_ID: &str = "bladestl";

const XTAL_HZ: u64 = 24_000_000;
const MAIN_CLOCK_HZ: u64 = XTAL_HZ / 8; // 3.0 MHz HD6309E
const AUDIO_CLOCK_HZ: u64 = XTAL_HZ / 16; // 1.5 MHz MC6809E
const YM2203_CLOCK_HZ: u32 = (XTAL_HZ / 8) as u32; // 3.0 MHz
const UPD7759_CLOCK_HZ: u32 = 640_000;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: usize = 264;
const VBLANK_LINE: usize = 240;
const REFRESH_HZ: f64 = 59.185606;
const MAIN_CYCLES_PER_LINE: u64 = MAIN_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 2;
const AUDIO_CYCLES_PER_LINE: u64 = AUDIO_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 1;

struct BoardState {
    is_trackball: bool,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    upd_rom: Vec<u8>,
    proms: Vec<u8>,
    work_ram: [u8; 0x2000],
    audio_ram: [u8; 0x800],
    k007342: K007342,
    k007420: K007420,
    k051733: K051733,
    hw_palette: KonamiPalette,
    ym: Ym2203Runner,
    upd: Upd7759Runner,
    rom_bank: u8,
    sprite_bank: u16,
    upd_bank: u8,
    sound_latch: u8,
    main_firq_pending: bool,
    audio_irq_line: bool,
    track_pos: [u8; 4],
    last_track: [u8; 4],
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn update_trackball_axes(&mut self) {
        if !self.is_trackball {
            return;
        }
        // Map P1/P2 sticks (and pointer delta for P1) onto the 4 quadrature trackball counters.
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);

        let mut p1_dy = 0i32;
        let mut p1_dx = 0i32;
        if p1.has(ArcadePad::UP) {
            p1_dy += 4;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_dy -= 4;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_dx -= 4;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_dx += 4;
        }
        p1_dx += self.input.pointer.dx.round() as i32;
        p1_dy -= self.input.pointer.dy.round() as i32;

        let mut p2_dx = 0i32;
        let mut p2_dy = 0i32;
        if p2.has(ArcadePad::LEFT) {
            p2_dx -= 4;
        }
        if p2.has(ArcadePad::RIGHT) {
            p2_dx += 4;
        }
        if p2.has(ArcadePad::UP) {
            p2_dy -= 4;
        }
        if p2.has(ArcadePad::DOWN) {
            p2_dy += 4;
        }

        // TRACKBALL.0 = P1 Y (reversed), TRACKBALL.1 = P1 X, TRACKBALL.2 = P2 X, TRACKBALL.3 = P2 Y.
        self.track_pos[0] = self.track_pos[0].wrapping_add(p1_dy as u8);
        self.track_pos[1] = self.track_pos[1].wrapping_add(p1_dx as u8);
        self.track_pos[2] = self.track_pos[2].wrapping_add(p2_dx as u8);
        self.track_pos[3] = self.track_pos[3].wrapping_add(p2_dy as u8);
    }

    fn trackball_r(&mut self, offset: usize) -> u8 {
        if !self.is_trackball {
            return 0xFF;
        }
        let idx = offset & 3;
        let curr = self.track_pos[idx];
        let delta = curr.wrapping_sub(self.last_track[idx]);
        self.last_track[idx] = curr;
        (delta & 0x80) | (curr >> 1)
    }

    fn coinsw_r(&self) -> u8 {
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut val = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            val &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            val &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            val &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            val &= !0x10;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            val &= !0x80;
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
        if pad.has(ArcadePad::BTN3) {
            val &= !0x40;
        }
        val
    }

    fn dsw1_r(&self) -> u8 {
        // KONAMI_COINAGE_ALT_LOC (0x00 is 4C/5C, not Free Play; default 1C/1C = 0xFF).
        let _ = self.config.free_play;
        0xFF
    }

    fn dsw2_r(&self) -> u8 {
        // Upright (0x00), Bonus 30s (0x18), Unused bits 0..1 high (0x03), Demo Sounds On (0x00).
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        0x1B | diff
    }
}

struct MainBus<'a> {
    st: &'a mut BoardState,
}

impl Hd6309Bus for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.st.k007342.read(usize::from(addr)),
            0x2000..=0x21FF => self.st.k007420.read(usize::from(addr - 0x2000)),
            0x2200..=0x23FF => self.st.k007342.scroll_r(usize::from(addr - 0x2200)),
            0x2400..=0x245F => self.st.hw_palette.read_u8(usize::from(addr - 0x2400)),
            0x2E00 => self.st.coinsw_r(),
            0x2E01 => self.st.player_r(0),
            0x2E02 => self.st.player_r(1),
            0x2E03 => self.st.dsw2_r(),
            0x2E40 => self.st.dsw1_r(),
            0x2F00..=0x2F03 => self.st.trackball_r(usize::from(addr - 0x2F00)),
            0x2F80..=0x2F9F => self.st.k051733.read(usize::from(addr - 0x2F80)),
            0x4000..=0x5FFF => self.st.work_ram[usize::from(addr - 0x4000)],
            0x6000..=0x7FFF => {
                let idx =
                    usize::from(self.st.rom_bank & 0x03) * 0x2000 + usize::from(addr - 0x6000);
                self.st.main_rom.get(idx).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.st.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.st.k007342.write(usize::from(addr), val),
            0x2000..=0x21FF => self.st.k007420.write(usize::from(addr - 0x2000), val),
            0x2200..=0x23FF => self.st.k007342.scroll_w(usize::from(addr - 0x2200), val),
            0x2400..=0x245F => self.st.hw_palette.write_u8(usize::from(addr - 0x2400), val),
            0x2600..=0x2607 => {
                self.st.k007342.vreg_w(usize::from(addr - 0x2600), val);
                self.st.k007420.flipscreen = self.st.k007342.flipscreen;
                self.st.k007420.wrap_y = self.st.k007342.sprite_wrap_y;
            }
            0x2E80 => {
                self.st.sound_latch = val;
                self.st.audio_irq_line = true;
            }
            0x2EC0 => {
                // Watchdog reset.
            }
            0x2F40 => {
                self.st.rom_bank = (val & 0x60) >> 5;
                self.st.sprite_bank = u16::from(val & 0x80) << 3;
            }
            0x2F80..=0x2F9F => self.st.k051733.write(usize::from(addr - 0x2F80), val),
            0x2FC0 => {}
            0x4000..=0x5FFF => self.st.work_ram[usize::from(addr - 0x4000)] = val,
            _ => {}
        }
    }
}

struct AudioBus<'a> {
    st: &'a mut BoardState,
}

impl M6809Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x07FF => self.st.audio_ram[usize::from(addr)],
            0x1000..=0x1001 => self.st.ym.chip.read_port((addr & 1) as u8),
            // uPD7759 /BUSY pin is active-low (0 = busy, 1 = idle).
            0x4000 => u8::from(!self.st.upd.chip.busy()),
            0x6000 => self.st.sound_latch,
            0x8000..=0xFFFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.st.audio_ram[usize::from(addr)] = val,
            0x1000..=0x1001 => {
                let port = (addr & 1) as u8;
                self.st.ym.chip.write_port(port, val);
                if port == 1 {
                    match self.st.ym.chip.addr {
                        0x0E => self.st.upd.chip.write_port(val),
                        0x0F => self.st.upd_bank = (val & 0x38) >> 3,
                        _ => {}
                    }
                }
            }
            0x3000 => {
                // uPD7759 /RESET (bit 0) and /START (bit 1) are active-low on hardware.
                self.st.upd.chip.set_reset((val & 1) == 0);
                let bank = usize::from(self.st.upd_bank & 0x07);
                let start = bank * 0x20000;
                let rom_slice = if start < self.st.upd_rom.len() {
                    &self.st.upd_rom[start..(start + 0x20000).min(self.st.upd_rom.len())]
                } else {
                    &[]
                };
                self.st.upd.chip.set_start((val & 2) == 0, rom_slice);
            }
            0x5000 => {
                self.st.audio_irq_line = false;
            }
            _ => {}
        }
    }
}

struct BladestlDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309Cpu,
    audio_cpu: M6809Cpu,
    st: BoardState,
    tile_gfx: GfxBank,
    spr_gfx: GfxBank,
    resolved_palette: KonamiPalette,
    surface: KonamiSurface,
    mixer: AudioMixer,
    main_cycle_rem: i64,
    audio_cycle_rem: i64,
}

impl BladestlDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?.to_vec();
        let upd_rom = rom_set.require_region("upd")?.to_vec();

        let tile_gfx = GfxBank::decode_packed_4bpp_8x8(tiles_rom);
        let spr_gfx = GfxBank::decode_packed_4bpp_8x8(sprites_rom);
        let is_trackball = matches!(rom_set.desc.shortname, "bladestll" | "bladestle");

        let st = BoardState {
            is_trackball,
            main_rom,
            audio_rom,
            upd_rom,
            proms,
            work_ram: [0; 0x2000],
            audio_ram: [0; 0x800],
            k007342: K007342::new(),
            k007420: K007420::new(0x3FF),
            k051733: K051733::new(),
            hw_palette: KonamiPalette::new(48, KonamiPalFormat::Xbgr555Be),
            ym: Ym2203Runner::new(YM2203_CLOCK_HZ, 0.45, 0.45),
            upd: Upd7759Runner::new(Upd7759Mode::Standalone, UPD7759_CLOCK_HZ),
            rom_bank: 0,
            sprite_bank: 0,
            upd_bank: 0,
            sound_latch: 0,
            main_firq_pending: false,
            audio_irq_line: false,
            track_pos: [0; 4],
            last_track: [0; 4],
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309Cpu::new(),
            audio_cpu: M6809Cpu::new(),
            st,
            tile_gfx,
            spr_gfx,
            resolved_palette: KonamiPalette::new(32 + 256, KonamiPalFormat::Xbgr555Be),
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
            audio_cycle_rem: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn rebuild_resolved_palette(&mut self) {
        for (i, slot) in self.resolved_palette.rgba[..0x20].iter_mut().enumerate() {
            *slot = self.st.hw_palette.get(i);
        }
        for (i, slot) in self.resolved_palette.rgba[0x20..0x120].iter_mut().enumerate() {
            let entry = usize::from(self.st.proms.get(i).copied().unwrap_or(0) & 0x0F) | 0x20;
            *slot = self.st.hw_palette.get(entry);
        }
    }

    fn run_main_cycles(&mut self, cycles: u64) {
        let firq_vec = u16::from_be_bytes([
            self.st.main_rom.get(0xFFF6).copied().unwrap_or(0),
            self.st.main_rom.get(0xFFF7).copied().unwrap_or(0),
        ]);
        let mut budget = (cycles as i64) + self.main_cycle_rem;
        while budget > 0 {
            let pre_firq_enabled = (self.main_cpu.cc & hd6309_cc::F) == 0;
            self.main_cpu.set_firq(self.st.main_firq_pending);
            let mut bus = MainBus { st: &mut self.st };
            let used = self.main_cpu.step(&mut bus);
            // Only clear HOLD_LINE FIRQ when FIRQ itself was taken (not when higher-priority NMI fired).
            if self.st.main_firq_pending && pre_firq_enabled && self.main_cpu.pc == firq_vec {
                self.st.main_firq_pending = false;
                self.main_cpu.set_firq(false);
            }
            budget -= i64::from(used);
        }
        self.main_cycle_rem = budget;
    }

    fn run_audio_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.audio_cycle_rem;
        while budget > 0 {
            self.audio_cpu.set_irq(self.st.audio_irq_line);
            let mut bus = AudioBus { st: &mut self.st };
            let used = self.audio_cpu.step(&mut bus);
            budget -= i64::from(used);
        }
        self.audio_cycle_rem = budget;
    }

    fn render_video(&mut self) {
        self.rebuild_resolved_palette();
        self.surface.clear(self.resolved_palette.get(0));
        let tile_cb = |layer: usize, _reg1: u8, raw_code: usize, attr: u8| {
            let code = raw_code | (usize::from(attr & 0x0F) << 8) | (usize::from(attr & 0x40) << 6);
            let fx = (attr & 0x10) != 0;
            let fy = (attr & 0x20) != 0;
            (code, layer * 16, fx, fy)
        };
        self.st.k007342.draw_layer(
            &mut self.surface,
            1,
            &self.tile_gfx,
            &self.resolved_palette,
            true,
            Some(0),
            0,
            tile_cb,
        );
        let sprite_bank = usize::from(self.st.sprite_bank);
        self.st.k007420.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.resolved_palette,
            |raw_code, raw_color| {
                let mut code = raw_code | ((usize::from(raw_color & 0xC0) << 2) + sprite_bank);
                code = (code << 2) | usize::from((raw_color & 0x30) >> 4);
                let pal_base = 32 + usize::from(raw_color & 0x0F) * 16;
                (code, pal_base)
            },
        );
        self.st.k007342.draw_layer(
            &mut self.surface,
            1,
            &self.tile_gfx,
            &self.resolved_palette,
            true,
            Some(1),
            0,
            tile_cb,
        );
        self.st.k007342.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.resolved_palette,
            false,
            Some(0),
            0,
            tile_cb,
        );
        self.st.k007342.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.resolved_palette,
            false,
            Some(1),
            0,
            tile_cb,
        );
    }
}

impl ArcadeDriver for BladestlDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX797: HD6309E @ 3 MHz + MC6809E @ 1.5 MHz, K007342 + K007420 + K051733, YM2203 + uPD7759"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        self.st.update_trackball_axes();
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.ym.begin_frame();
        self.st.upd.begin_frame();

        let main_per_line = scale_cycles(MAIN_CYCLES_PER_LINE, self.st.config.cpu_speed_percent);
        let ym_clocks_per_line = f64::from(YM2203_CLOCK_HZ) / (REFRESH_HZ * TOTAL_LINES as f64);
        let seconds_per_line = 1.0 / (REFRESH_HZ * TOTAL_LINES as f64);

        for line in 0..TOTAL_LINES {
            if line == 0 {
                let _ = self.st.k051733.clock_nmi(false);
            } else if line == VBLANK_LINE {
                if self.st.k007342.int_enabled {
                    self.st.main_firq_pending = true;
                }
                if self.st.k051733.clock_nmi(true) {
                    self.main_cpu.set_nmi(true);
                    self.main_cpu.set_nmi(false);
                }
            }

            self.run_main_cycles(main_per_line);
            self.run_audio_cycles(AUDIO_CYCLES_PER_LINE);
            self.st.ym.advance(ym_clocks_per_line, render_audio);
            let bank = usize::from(self.st.upd_bank & 0x07);
            let start = bank * 0x20000;
            let rom_slice = if start < self.st.upd_rom.len() {
                &self.st.upd_rom[start..(start + 0x20000).min(self.st.upd_rom.len())]
            } else {
                &[]
            };
            self.st.upd.advance_seconds(seconds_per_line, rom_slice, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.ym.mix_into(&mut self.mixer);
            self.st.upd.mix_into(&mut self.mixer, route(0.60, UPD7759));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        self.st.audio_ram.fill(0);
        self.st.k007342.reset();
        self.st.k007420.reset();
        self.st.k051733.reset();
        self.st.hw_palette.reset();
        self.st.ym.reset();
        self.st.upd.reset();
        self.st.rom_bank = 0;
        self.st.sprite_bank = 0;
        self.st.upd_bank = 0;
        self.st.sound_latch = 0;
        self.st.main_firq_pending = false;
        self.st.audio_irq_line = false;
        self.st.track_pos = [0; 4];
        self.st.last_track = [0; 4];
        self.main_cycle_rem = 0;
        self.audio_cycle_rem = 0;
        self.mixer.reset();
        {
            let mut bus = MainBus { st: &mut self.st };
            self.main_cpu.reset(&mut bus);
        }
        {
            let mut bus = AudioBus { st: &mut self.st };
            self.audio_cpu.reset(&mut bus);
        }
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
        io.section(*b"BLDS", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.st.work_ram);
            io.bytes(&mut self.st.audio_ram);
            self.st.k007342.state(io);
            self.st.k007420.state(io);
            self.st.k051733.state(io);
            self.st.hw_palette.state(io);
            self.st.ym.state(io);
            self.st.upd.state(io);
            self.st.rom_bank.state(io);
            self.st.sprite_bank.state(io);
            self.st.upd_bank.state(io);
            self.st.sound_latch.state(io);
            self.st.main_firq_pending.state(io);
            self.st.audio_irq_line.state(io);
            io.bytes(&mut self.st.track_pos);
            io.bytes(&mut self.st.last_track);
            self.main_cycle_rem.state(io);
            self.audio_cycle_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }
}

/// Instantiates a Blades of Steel board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BladestlDriver::new(rom_set, config)?))
}
