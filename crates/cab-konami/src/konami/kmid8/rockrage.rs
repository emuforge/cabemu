//! Konami Rock'n Rage / Koi no Hotrock (`GX620`, 1986) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/rockrage.cpp`
//! - `src/mame/konami/k007342.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - Main CPU: Hitachi HD6309E @ 3.0 MHz (`24 MHz / 8`), 8 x 8 KiB banked ROM (`0x6000..=0x7FFF`)
//! - Sound CPU: Motorola MC6809E @ 1.5 MHz (`24 MHz / 16`), soundlatch IRQ cleared on read
//! - Video: Konami `K007342` dual 64x32 tilemap + `K007420` 64-sprite zooming generator,
//!   64-entry little-endian `xBGR555` palette RAM with 3 x 256-byte indirect lookup PROMs
//! - Audio: Yamaha YM2151 (OPM) stereo @ 3.579545 MHz + Sanyo VLM5030 LPC speech @ 3.579545 MHz
//! - Screen: `256 x 224` visible (`384 x 264` raster, `59.185606 Hz`, `Horizontal`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{VLM5030, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu, cc as hd6309_cc};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_state::{StateIo, Stateful};

use super::common::{
    Vlm5030Runner, Ym2151Runner, frame_audio_samples, read_pad_with_stick, scale_cycles,
};
use crate::konami::chips::{
    GfxBank, K007342, K007420, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Rock'n Rage / Koi no Hotrock.
pub const DRIVER_ID: &str = "rockrage";

const XTAL_HZ: u64 = 24_000_000;
const MAIN_CLOCK_HZ: u64 = XTAL_HZ / 8; // 3.0 MHz HD6309E
const AUDIO_CLOCK_HZ: u64 = XTAL_HZ / 16; // 1.5 MHz MC6809E
const SOUND_XTAL_HZ: u32 = 3_579_545;
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: usize = 264;
const VBLANK_LINE: usize = 240;
const REFRESH_HZ: f64 = 59.185606;
const MAIN_CYCLES_PER_LINE: u64 = MAIN_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 2;
const AUDIO_CYCLES_PER_LINE: u64 = AUDIO_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 1;

struct BoardState {
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    vlm_rom: Vec<u8>,
    proms: Vec<u8>,
    work_ram: [u8; 0x2000],
    audio_ram: [u8; 0x800],
    k007342: K007342,
    k007420: K007420,
    hw_palette: KonamiPalette,
    ym: Ym2151Runner,
    vlm: Vlm5030Runner,
    rom_bank: u8,
    vreg: u8,
    sound_latch: u8,
    main_irq_pending: bool,
    audio_irq_line: bool,
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn system_r(&self) -> u8 {
        // Bits 0..4 are ACTIVE_HIGH; bits 5..7 are ACTIVE_LOW DIP/service switches.
        let p1 = read_pad_with_stick(&self.input, 0);
        let p2 = read_pad_with_stick(&self.input, 1);
        let mut val = 0xE0u8; // Flip Off (0x20), Unused (0x40), Service Off (0x80)
        if p1.has(ArcadePad::COIN) {
            val |= 0x01;
        }
        if p2.has(ArcadePad::COIN) {
            val |= 0x02;
        }
        if p1.has(ArcadePad::SERVICE) {
            val |= 0x04;
        }
        if p1.has(ArcadePad::START) {
            val |= 0x08;
        }
        if p2.has(ArcadePad::START) {
            val |= 0x10;
        }
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            val &= !0x80;
        }
        val
    }

    fn player_r(&self, player: usize) -> u8 {
        // Joystick and buttons are ACTIVE_HIGH on GX620.
        let pad = read_pad_with_stick(&self.input, player);
        let mut val = if player == 0 { 0x80u8 } else { 0x00u8 }; // SW3:4 Stereo = 0x80
        if pad.has(ArcadePad::LEFT) {
            val |= 0x01;
        }
        if pad.has(ArcadePad::RIGHT) {
            val |= 0x02;
        }
        if pad.has(ArcadePad::UP) {
            val |= 0x04;
        }
        if pad.has(ArcadePad::DOWN) {
            val |= 0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            val |= 0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            val |= 0x20;
        }
        val
    }

    fn dsw1_r(&self) -> u8 {
        if self.config.free_play { 0xF0 } else { 0xFF }
    }

    fn dsw2_r(&self) -> u8 {
        // 3 lives (0x01), Upright (0x00), Bonus 30k&70k (0x08), Freeze Off (0x10), Demo Sounds On (0x00).
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        0x19 | diff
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
            0x2400..=0x247F => self.st.hw_palette.read_u8(usize::from(addr - 0x2400)),
            0x2E00 => self.st.system_r(),
            0x2E01 => self.st.player_r(0),
            0x2E02 => self.st.player_r(1),
            0x2E03 => self.st.dsw2_r(),
            0x2E40 => self.st.dsw1_r(),
            0x4000..=0x5FFF => self.st.work_ram[usize::from(addr - 0x4000)],
            0x6000..=0x7FFF => {
                let idx = 0x10000
                    + usize::from(self.st.rom_bank & 0x07) * 0x2000
                    + usize::from(addr - 0x6000);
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
            0x2400..=0x247F => self.st.hw_palette.write_u8(usize::from(addr - 0x2400), val),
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
            0x2F00 => {
                self.st.vreg = val;
            }
            0x2F40 => {
                self.st.rom_bank = (val & 0x70) >> 4;
            }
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
            0x3000 => u8::from(self.st.vlm.chip.bsy()),
            0x5000 => {
                self.st.audio_irq_line = false;
                self.st.sound_latch
            }
            0x6000..=0x6001 => self.st.ym.chip.read_port((addr & 1) as u8),
            0x7000..=0x77FF => self.st.audio_ram[usize::from(addr - 0x7000)],
            0x8000..=0xFFFF => self.st.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000 => self.st.vlm.chip.write_data(val),
            0x4000 => {
                self.st.vlm.chip.set_rst((val & 0x02) != 0);
                self.st.vlm.chip.set_st((val & 0x01) != 0, &self.st.vlm_rom);
            }
            0x6000..=0x6001 => self.st.ym.chip.write_port((addr & 1) as u8, val),
            0x7000..=0x77FF => self.st.audio_ram[usize::from(addr - 0x7000)] = val,
            _ => {}
        }
    }
}

struct RockrageDriver {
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

impl RockrageDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?.to_vec();
        let vlm_rom = rom_set.require_region("vlm")?.to_vec();

        let tile_gfx = GfxBank::decode_packed_4bpp_8x8(tiles_rom);
        let spr_gfx = GfxBank::decode_packed_4bpp_8x8(sprites_rom);

        let st = BoardState {
            main_rom,
            audio_rom,
            vlm_rom,
            proms,
            work_ram: [0; 0x2000],
            audio_ram: [0; 0x800],
            k007342: K007342::new(),
            k007420: K007420::new(0x3FF),
            hw_palette: KonamiPalette::new(64, KonamiPalFormat::Xbgr555Le),
            ym: Ym2151Runner::new(SOUND_XTAL_HZ),
            vlm: Vlm5030Runner::new(SOUND_XTAL_HZ),
            rom_bank: 0,
            vreg: 0,
            sound_latch: 0,
            main_irq_pending: false,
            audio_irq_line: false,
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
            resolved_palette: KonamiPalette::new(256 * 3, KonamiPalFormat::Xbgr555Le),
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
            audio_cycle_rem: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn rebuild_resolved_palette(&mut self) {
        for (i, slot) in self.resolved_palette.rgba.iter_mut().enumerate() {
            let colorbase = (i / 256) * 16;
            let entry = usize::from(self.st.proms.get(i).copied().unwrap_or(0) & 0x0F) | colorbase;
            *slot = self.st.hw_palette.get(entry);
        }
    }

    fn run_main_cycles(&mut self, cycles: u64) {
        let mut budget = (cycles as i64) + self.main_cycle_rem;
        while budget > 0 {
            let pre_irq_enabled = (self.main_cpu.cc & hd6309_cc::I) == 0;
            self.main_cpu.set_irq(self.st.main_irq_pending);
            let will_take_irq = self.st.main_irq_pending && pre_irq_enabled;
            let mut bus = MainBus { st: &mut self.st };
            let used = self.main_cpu.step(&mut bus);
            if will_take_irq {
                self.st.main_irq_pending = false;
                self.main_cpu.set_irq(false);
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
        let vreg = self.st.vreg;
        let tile_cb = move |layer: usize, reg1: u8, raw_code: usize, attr: u8| {
            let code = if layer == 1 {
                raw_code | (usize::from(attr & 0x40) << 2) | (usize::from(vreg & 0x04) << 7)
            } else {
                raw_code
                    | (usize::from(attr & 0x40) << 2)
                    | (usize::from(reg1 & 0x03) << 10)
                    | (usize::from(vreg & 0x04) << 7)
                    | (usize::from(vreg & 0x08) << 9)
            };
            let color = layer * 16 + usize::from(attr & 0x0F);
            let fx = (attr & 0x10) != 0;
            let fy = (attr & 0x20) != 0;
            (code, color * 16, fx, fy)
        };

        self.st.k007342.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.resolved_palette,
            true,
            Some(0),
            0,
            tile_cb,
        );
        self.st.k007342.draw_layer(
            &mut self.surface,
            1,
            &self.tile_gfx,
            &self.resolved_palette,
            false,
            Some(0),
            0,
            tile_cb,
        );
        self.st.k007420.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.resolved_palette,
            |raw_code, raw_color| {
                let bank_bits =
                    (usize::from(raw_color & 0x80) << 1) * (usize::from(vreg & 0x03) << 1);
                let mut code = raw_code | (usize::from(raw_color & 0x40) << 2) | bank_bits;
                code = (code << 2) | usize::from((raw_color & 0x30) >> 4);
                let pal_base = 512 + usize::from(raw_color & 0x0F) * 16;
                (code, pal_base)
            },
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
        self.st.k007342.draw_layer(
            &mut self.surface,
            1,
            &self.tile_gfx,
            &self.resolved_palette,
            false,
            Some(1),
            0,
            tile_cb,
        );
    }
}

impl ArcadeDriver for RockrageDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX620: HD6309E @ 3 MHz + MC6809E @ 1.5 MHz, K007342 + K007420, YM2151 + VLM5030"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.ym.begin_frame();
        self.st.vlm.begin_frame();

        let main_per_line = scale_cycles(MAIN_CYCLES_PER_LINE, self.st.config.cpu_speed_percent);
        let ym_clocks_per_line = f64::from(SOUND_XTAL_HZ) / (REFRESH_HZ * TOTAL_LINES as f64);
        let seconds_per_line = 1.0 / (REFRESH_HZ * TOTAL_LINES as f64);

        for line in 0..TOTAL_LINES {
            if line == VBLANK_LINE && self.st.k007342.int_enabled {
                self.st.main_irq_pending = true;
            }
            self.run_main_cycles(main_per_line);
            self.run_audio_cycles(AUDIO_CYCLES_PER_LINE);
            self.st.ym.advance(ym_clocks_per_line, render_audio);
            self.st.vlm.advance_seconds(seconds_per_line, &self.st.vlm_rom, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.ym.mix_into(&mut self.mixer, route(0.30, YM2151));
            self.st.vlm.mix_into(&mut self.mixer, route(0.60, VLM5030));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.work_ram.fill(0);
        self.st.audio_ram.fill(0);
        self.st.k007342.reset();
        self.st.k007420.reset();
        self.st.hw_palette.reset();
        self.st.ym.reset();
        self.st.vlm.reset();
        self.st.rom_bank = 0;
        self.st.vreg = 0;
        self.st.sound_latch = 0;
        self.st.main_irq_pending = false;
        self.st.audio_irq_line = false;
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
        io.section(*b"RCKR", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.st.work_ram);
            io.bytes(&mut self.st.audio_ram);
            self.st.k007342.state(io);
            self.st.k007420.state(io);
            self.st.hw_palette.state(io);
            self.st.ym.state(io);
            self.st.vlm.state(io);
            self.st.rom_bank.state(io);
            self.st.vreg.state(io);
            self.st.sound_latch.state(io);
            self.st.main_irq_pending.state(io);
            self.st.audio_irq_line.state(io);
            self.main_cycle_rem.state(io);
            self.audio_cycle_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.work_ram)
    }
}

/// Instantiates a Rock'n Rage / Koi no Hotrock board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(RockrageDriver::new(rom_set, config)?))
}
