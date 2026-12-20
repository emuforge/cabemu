//! Konami Battlantis / Rack 'em Up / The Hustler (`GX777` / `GX765`, 1987) arcade board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/konami/battlnts.cpp`
//! - `src/mame/konami/k007342.cpp`
//! - `src/mame/konami/konamipt.h`
//!
//! Hardware overview:
//! - Main CPU: Hitachi HD6309E @ 3.0 MHz (`24 MHz / 8`), banked 16 KiB ROM window (`0x4000..=0x7FFF`)
//! - Sound CPU: Zilog Z80 @ 4.0 MHz (`24 MHz / 6`), IM1 IRQ triggered via main CPU write (`0x2E18`)
//! - Video: Konami `K007342` dual 64x32 tilemap (layer 0 displayed; layer 1 RAM doubles as main work RAM)
//!   and `K007420` 64-sprite zooming generator, 128-entry big-endian `xBGR555` palette RAM
//! - Audio: Dual Yamaha YM3812 (OPL2) @ 3.0 MHz (`24 MHz / 8`)
//! - Screen: `256 x 224` visible (`384 x 264` raster, `59.185606 Hz`, `Rotate90`)

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{OPL, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu, cc as hd6309_cc};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{OplRunner, frame_audio_samples, read_pad_with_stick, scale_cycles};
use crate::konami::chips::{
    GfxBank, K007342, K007420, KonamiPalFormat, KonamiPalette, KonamiSurface,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Konami Battlantis / Rack 'em Up / The Hustler.
pub const DRIVER_ID: &str = "battlnts";

const XTAL_HZ: u64 = 24_000_000;
const MAIN_CLOCK_HZ: u64 = XTAL_HZ / 8; // 3.0 MHz HD6309E
const AUDIO_CLOCK_HZ: u64 = XTAL_HZ / 6; // 4.0 MHz Z80
const OPL_CLOCK_HZ: u32 = (XTAL_HZ / 8) as u32; // 3.0 MHz YM3812
const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const TOTAL_LINES: usize = 264;
const VBLANK_LINE: usize = 240;
const REFRESH_HZ: f64 = 59.185606;
const MAIN_CYCLES_PER_LINE: u64 = MAIN_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 2;
const AUDIO_CYCLES_PER_LINE: u64 = AUDIO_CLOCK_HZ / (60 * TOTAL_LINES as u64) + 3;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Variant {
    Battlnts,
    Rackemup,
    TheHustl,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "rackemup" => Self::Rackemup,
            "thehustl" | "thehustlj" => Self::TheHustl,
            _ => Self::Battlnts,
        }
    }
}

struct BoardState {
    variant: Variant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    audio_ram: [u8; 0x800],
    k007342: K007342,
    k007420: K007420,
    palette: KonamiPalette,
    ym1: OplRunner,
    ym2: OplRunner,
    rom_bank: u8,
    sprite_bank: u16,
    sound_latch: u8,
    main_irq_pending: bool,
    audio_irq_pending: bool,
    input: FrameInput,
    config: DriverConfig,
}

impl BoardState {
    fn dsw1(&self) -> u8 {
        if self.config.free_play { 0xF0 } else { 0xFF }
    }

    fn dsw2(&self) -> u8 {
        // Default: 3 lives/balls (0x02), Upright (0x00), Bonus/Aim default, Demo Sounds On (0x00).
        let base = match self.variant {
            Variant::Battlnts => 0x1A,
            Variant::Rackemup | Variant::TheHustl => 0x12,
        };
        let diff = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        base | diff
    }

    fn dsw3(&self) -> u8 {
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
        // Bit 5 = Flip Screen (1 = Off), Bit 6 = Upright Controls (1 = Single).
        if self.input.service_active || p1.has(ArcadePad::TEST) {
            val &= !0x80;
        }
        val
    }

    fn player_port(&self, player: usize) -> u8 {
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
        if !matches!(self.variant, Variant::Battlnts) && pad.has(ArcadePad::BTN2) {
            val &= !0x20;
        }
        if player == 0 && matches!(self.variant, Variant::Battlnts) {
            // SW3:4 Allow Continue (0 = 5 Times, default).
            val &= !0x80;
        }
        val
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
            0x2400..=0x24FF => self.st.palette.read_u8(usize::from(addr - 0x2400)),
            0x2E00 => self.st.dsw1(),
            0x2E01 => self.st.player_port(1),
            0x2E02 => self.st.player_port(0),
            0x2E03 => self.st.dsw3(),
            0x2E04 => self.st.dsw2(),
            0x4000..=0x7FFF => {
                let bank_off = 0x10000 + usize::from(self.st.rom_bank & 0x03) * 0x4000;
                let idx = bank_off + usize::from(addr - 0x4000);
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
            0x2400..=0x24FF => self.st.palette.write_u8(usize::from(addr - 0x2400), val),
            0x2600..=0x2607 => {
                self.st.k007342.vreg_w(usize::from(addr - 0x2600), val);
                self.st.k007420.flipscreen = self.st.k007342.flipscreen;
                self.st.k007420.wrap_y = self.st.k007342.sprite_wrap_y;
            }
            0x2E08 => {
                self.st.rom_bank = (val & 0xC0) >> 6;
            }
            0x2E0C => {
                self.st.sprite_bank = 1024 * u16::from(val & 1);
            }
            0x2E10 => {
                // Watchdog reset.
            }
            0x2E14 => {
                self.st.sound_latch = val;
            }
            0x2E18 => {
                self.st.audio_irq_pending = true;
            }
            _ => {}
        }
    }
}

struct AudioBus<'a> {
    st: &'a mut BoardState,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.st.audio_rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.st.audio_ram[usize::from(address - 0x8000)],
            0xA000..=0xA001 => self.st.ym1.chip.read_port((address & 1) as u8),
            0xC000..=0xC001 => self.st.ym2.chip.read_port((address & 1) as u8),
            0xE000 => self.st.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, _at: u64) {
        match address {
            0x8000..=0x87FF => self.st.audio_ram[usize::from(address - 0x8000)] = value,
            0xA000..=0xA001 => self.st.ym1.chip.write_port((address & 1) as u8, value),
            0xC000..=0xC001 => self.st.ym2.chip.write_port((address & 1) as u8, value),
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
        self.st.audio_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.st.audio_irq_pending = false;
        0xFF
    }
}

struct BattlntsDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309Cpu,
    audio_cpu: Z80Cpu,
    st: BoardState,
    tile_gfx: GfxBank,
    spr_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    main_cycle_rem: i64,
}

impl BattlntsDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let tiles_rom = rom_set.require_region("tiles")?;
        let sprites_rom = rom_set.require_region("sprites")?;

        let tile_gfx = GfxBank::decode_packed_4bpp_8x8(tiles_rom);
        let spr_gfx = GfxBank::decode_packed_4bpp_8x8(sprites_rom);

        let st = BoardState {
            variant: Variant::from_shortname(rom_set.desc.shortname),
            main_rom,
            audio_rom,
            audio_ram: [0; 0x800],
            k007342: K007342::new(),
            k007420: K007420::new(0x3FF),
            palette: KonamiPalette::new(128, KonamiPalFormat::Xbgr555Be),
            ym1: OplRunner::ym3812(OPL_CLOCK_HZ),
            ym2: OplRunner::ym3812(OPL_CLOCK_HZ),
            rom_bank: 0,
            sprite_bank: 0,
            sound_latch: 0,
            main_irq_pending: false,
            audio_irq_pending: false,
            input: FrameInput::default(),
            config: *config,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309Cpu::new(),
            audio_cpu: crate::z80::power_on(),
            st,
            tile_gfx,
            spr_gfx,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 16),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            main_cycle_rem: 0,
        };
        drv.reset();
        Ok(drv)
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

    fn render_video(&mut self) {
        self.surface.clear(self.st.palette.get(0));
        let tile_cb = |_layer: usize, _reg1: u8, raw_code: usize, attr: u8| {
            let code = raw_code | (usize::from(attr & 0x0F) << 9) | (usize::from(attr & 0x40) << 2);
            let fx = (attr & 0x10) != 0;
            let fy = (attr & 0x20) != 0;
            (code, 0usize, fx, fy)
        };
        self.st.k007342.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.st.palette,
            true,
            Some(0),
            0,
            tile_cb,
        );
        let sprite_bank = usize::from(self.st.sprite_bank);
        self.st.k007420.draw_sprites(
            &mut self.surface,
            &self.spr_gfx,
            &self.st.palette,
            |raw_code, raw_color| {
                let mut code = raw_code | (usize::from(raw_color & 0xC0) << 2) | sprite_bank;
                code = (code << 2) | usize::from((raw_color & 0x30) >> 4);
                (code, 4 * 16)
            },
        );
        self.st.k007342.draw_layer(
            &mut self.surface,
            0,
            &self.tile_gfx,
            &self.st.palette,
            true,
            Some(1),
            0,
            tile_cb,
        );
    }
}

impl ArcadeDriver for BattlntsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX777/GX765: HD6309E @ 3 MHz + Z80 @ 4 MHz, K007342 + K007420, 2x YM3812"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.st.input = *input;
        let out_samples = frame_audio_samples(self.mixer.sample_rate(), REFRESH_HZ);
        self.mixer.begin_frame(out_samples);
        self.st.ym1.begin_frame();
        self.st.ym2.begin_frame();

        let main_per_line = scale_cycles(MAIN_CYCLES_PER_LINE, self.st.config.cpu_speed_percent);
        let opl_clocks_per_line = f64::from(OPL_CLOCK_HZ) / (REFRESH_HZ * TOTAL_LINES as f64);

        for line in 0..TOTAL_LINES {
            if line == VBLANK_LINE && self.st.k007342.int_enabled {
                self.st.main_irq_pending = true;
            }
            self.run_main_cycles(main_per_line);

            let audio_target = self.audio_cpu.cycles().saturating_add(AUDIO_CYCLES_PER_LINE);
            {
                let mut bus = AudioBus { st: &mut self.st };
                self.audio_cpu.run(&mut bus, audio_target);
            }

            self.st.ym1.advance(opl_clocks_per_line, render_audio);
            self.st.ym2.advance(opl_clocks_per_line, render_audio);
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.st.ym1.mix_into(&mut self.mixer, route(1.0, OPL));
            self.st.ym2.mix_into(&mut self.mixer, route(1.0, OPL));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.st.audio_ram.fill(0);
        self.st.k007342.reset();
        self.st.k007420.reset();
        self.st.palette.reset();
        self.st.ym1.reset();
        self.st.ym2.reset();
        self.st.rom_bank = 0;
        self.st.sprite_bank = 0;
        self.st.sound_latch = 0;
        self.st.main_irq_pending = false;
        self.st.audio_irq_pending = false;
        self.main_cycle_rem = 0;
        self.mixer.reset();
        {
            let mut bus = MainBus { st: &mut self.st };
            self.main_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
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
        io.section(*b"BTLN", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            io.bytes(&mut self.st.audio_ram);
            self.st.k007342.state(io);
            self.st.k007420.state(io);
            self.st.palette.state(io);
            self.st.ym1.state(io);
            self.st.ym2.state(io);
            self.st.rom_bank.state(io);
            self.st.sprite_bank.state(io);
            self.st.sound_latch.state(io);
            self.st.main_irq_pending.state(io);
            self.st.audio_irq_pending.state(io);
            self.main_cycle_rem.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.st.k007342.ram[0x1000..0x2000])
    }
}

/// Instantiates a Battlantis / Rack 'em Up / The Hustler board driver.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BattlntsDriver::new(rom_set, config)?))
}
