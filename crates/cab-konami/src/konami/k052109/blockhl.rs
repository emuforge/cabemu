//! Konami Block Hole / Quarth (`GX973`, 1989) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Konami `052526` (`052001`-compatible) @ 3.000 MHz (`24 MHz / 8` E-clock)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Video: Konami `052109` 3-layer tilemap + Konami `051960` / `051937` sprites,
//!   1024-entry big-endian xBGR555 palette (`288x224`, `ROT0`)
//! - Sound: Yamaha YM2151 OPM @ 3.579545 MHz
//!
//! Hardware memory maps, callbacks, and DIP switches are derived from audited
//! MAME `mame0289` `blockhl.cpp` (`BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::AudioMixer;
use cab_sched::levels::{YM2151, route};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309, Variant};
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80};

use crate::konami::chips::{
    GfxBank, K051960, K052109, KonamiPalFormat, KonamiPalette, KonamiSurface,
    k051960::K051960Sprite, k052109::K052109Tile,
};
use crate::konami::k052109::common::{
    K052109_AUDIO_FRAMES, K052109_REFRESH_HZ, K052109_TOTAL_LINES, K052109_VBLANK_LINE, PMASK_1,
    new_k052109, new_mixer, pack_konami_player,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Block Hole / Quarth boards.
pub const DRIVER_ID: &str = "konami_blockhl";

const MAIN_CLOCK_HZ: f64 = 3_000_000.0;
const SOUND_CLOCK_HZ: f64 = 3_579_545.0;
const YM_SAMPLE_RATE: f64 = SOUND_CLOCK_HZ / 64.0;

#[inline]
fn tile_callback(layer: usize, _bank: u8, code: usize, attr: u8) -> K052109Tile {
    const LAYER_COLORBASE: [usize; 3] = [0, 256 / 16, 512 / 16];
    let final_code = code | (usize::from(attr & 0x0F) << 8);
    let color = LAYER_COLORBASE[layer] + usize::from((attr & 0xE0) >> 5);
    K052109Tile { code: final_code, color, flip_x: false, category: 0 }
}

#[inline]
fn sprite_callback(code: usize, color: u8, shadow: bool) -> K051960Sprite {
    let priority = if (color & 0x10) != 0 { PMASK_1 } else { 0 };
    K051960Sprite { code, color: 48 + usize::from(color & 0x0F), priority, shadow }
}

struct BlockhlMain {
    main_rom: Vec<u8>,
    char_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    work_ram: Vec<u8>,
    palette: KonamiPalette,
    k052109: K052109,
    k051960: K051960,
    rom_bank: u8,
    palette_selected: bool,
    sound_latch: u8,
    sound_irq_trigger: bool,
    main_irq_clear: bool,
    port_p1: u8,
    port_p2: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl BlockhlMain {
    fn read_k052109_051960(&mut self, offset: usize) -> u8 {
        if !self.k052109.rmrd_line {
            if (0x3800..0x3808).contains(&offset) {
                self.k051960.read_1937(offset - 0x3800, &self.sprite_rom, sprite_callback)
            } else if offset < 0x3C00 {
                self.k052109.read(offset, &self.char_rom, tile_callback)
            } else {
                self.k051960.read(offset - 0x3C00, &self.sprite_rom, sprite_callback)
            }
        } else {
            self.k052109.read(offset, &self.char_rom, tile_callback)
        }
    }

    fn write_k052109_051960(&mut self, offset: usize, val: u8) {
        if (0x3800..0x3808).contains(&offset) {
            let _ = self.k051960.write_1937(offset - 0x3800, val);
        } else if offset < 0x3C00 {
            let (_, _, clr_irq) = self.k052109.write(offset, val);
            if clr_irq {
                self.main_irq_clear = true;
            }
        } else {
            self.k051960.write(offset - 0x3C00, val);
        }
    }
}

impl Hd6309Bus for BlockhlMain {
    fn read(&mut self, addr: u16) -> u8 {
        let a = usize::from(addr);
        match addr {
            0x1F94 => self.dsw3,
            0x1F95 => self.port_p1,
            0x1F96 => self.port_p2,
            0x1F97 => self.dsw1,
            0x1F98 => self.dsw2,
            0x0000..=0x3FFF => self.read_k052109_051960(a),
            0x4000..=0x57FF => self.work_ram[a - 0x4000],
            0x5800..=0x5FFF => {
                if self.palette_selected {
                    self.palette.read_u8(a - 0x5800)
                } else {
                    self.work_ram[a - 0x4000]
                }
            }
            0x6000..=0x7FFF => {
                let off = usize::from(self.rom_bank & 0x03) * 0x2000 + (a - 0x6000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(a).copied().unwrap_or(0xFF),
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        let a = usize::from(addr);
        match addr {
            0x1F84 => self.sound_latch = val,
            0x1F88 => self.sound_irq_trigger = true,
            0x1F8C => {} // watchdog
            0x0000..=0x3FFF => self.write_k052109_051960(a, val),
            0x4000..=0x57FF => self.work_ram[a - 0x4000] = val,
            0x5800..=0x5FFF => {
                if self.palette_selected {
                    self.palette.write_u8(a - 0x5800, val);
                } else {
                    self.work_ram[a - 0x4000] = val;
                }
            }
            _ => {}
        }
    }

    fn set_line(&mut self, val: u8) {
        self.rom_bank = val & 0x03;
        self.palette_selected = (val & 0x20) == 0;
        self.k052109.set_rmrd((val & 0x40) != 0);
    }
}

struct BlockhlSound {
    audio_rom: Vec<u8>,
    sound_ram: [u8; 0x800],
    sound_latch: u8,
    irq_pending: bool,
    ym2151: Ym2151,
}

impl Z80Bus for BlockhlSound {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)],
            0xA000 => self.sound_latch,
            0xC000..=0xC001 => self.ym2151.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.sound_ram[usize::from(addr - 0x8000)] = val,
            0xC000 => self.ym2151.write_address(val),
            0xC001 => self.ym2151.write_data(val),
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
        self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.irq_pending = false;
        0xFF
    }
}

/// Konami Block Hole / Quarth (`GX973`) arcade board driver.
pub struct BlockhlDriver {
    desc: &'static RomSetDesc,
    main_cpu: Hd6309,
    sound_cpu: Z80,
    main: BlockhlMain,
    sound: BlockhlSound,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    config: DriverConfig,
    main_frac: f64,
    sound_frac: f64,
    ym_frac: f64,
    ym_buf: Vec<i16>,
    audio_out: Vec<i16>,
}

impl BlockhlDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let char_rom = rom_set.require_region("k052109")?.to_vec();
        let sprite_rom = rom_set.require_region("k051960")?.to_vec();

        let tile_gfx = GfxBank::decode_k052109(&char_rom);
        let sprite_gfx = GfxBank::decode_k051960_or_244(&sprite_rom, false);

        let main = BlockhlMain {
            main_rom,
            char_rom,
            sprite_rom,
            work_ram: vec![0; 0x2000],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            k052109: new_k052109(),
            k051960: K051960::new(),
            rom_bank: 0,
            palette_selected: true,
            sound_latch: 0,
            sound_irq_trigger: false,
            main_irq_clear: false,
            port_p1: 0xFF,
            port_p2: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5F,
            dsw3: 0xFF,
        };

        let sound = BlockhlSound {
            audio_rom,
            sound_ram: [0; 0x800],
            sound_latch: 0,
            irq_pending: false,
            ym2151: Ym2151::new(),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            main_cpu: Hd6309::with_variant(Variant::Konami052001),
            sound_cpu: crate::z80::power_on(),
            main,
            sound,
            tile_gfx,
            sprite_gfx,
            surface: KonamiSurface::new(288, 224, 16, 16),
            mixer: new_mixer(),
            config: *config,
            main_frac: 0.0,
            sound_frac: 0.0,
            ym_frac: 0.0,
            ym_buf: Vec::with_capacity(2048),
            audio_out: Vec::new(),
        };
        drv.update_dips();
        drv.reset();
        Ok(drv)
    }

    fn update_dips(&mut self) {
        let mut dsw1 = 0xFFu8;
        if self.config.free_play {
            dsw1 &= 0xF0;
        }
        let diff_bits: u8 = match self.config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Default | Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        // Lives = 1 (0x01), unused bits 1..4 high (0x1E), Demo Sounds On (0x00)
        self.main.dsw1 = dsw1;
        self.main.dsw2 = 0x1F | diff_bits;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.main.port_p1 = pack_konami_player(input.pads[0], true, true);
        self.main.port_p2 = pack_konami_player(input.pads[1], true, true);

        let mut dsw3 = 0xFFu8;
        if input.pads[0].has(ArcadePad::COIN) {
            dsw3 &= !0x01;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            dsw3 &= !0x02;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            dsw3 &= !0x04;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dsw3 &= !0x40;
        }
        self.main.dsw3 = dsw3;
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_B,
            &self.tile_gfx,
            &self.main.palette,
            true,
            None,
            0,
            0xFF,
            tile_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_A,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            1,
            0xFF,
            tile_callback,
        );
        self.main.k051960.draw_sprites(
            &mut self.surface,
            &self.sprite_gfx,
            &self.main.palette,
            -1,
            -1,
            sprite_callback,
        );
        self.main.k052109.draw_layer(
            &mut self.surface,
            K052109::LAYER_FIX,
            &self.tile_gfx,
            &self.main.palette,
            false,
            None,
            0,
            0xFF,
            tile_callback,
        );
    }
}

impl ArcadeDriver for BlockhlDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Konami GX973: K052526 @ 3.00 MHz, Z80 @ 3.58 MHz, K052109, K051960, YM2151".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.ym_buf.clear();

        let speed = f64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100.0;
        let line_hz = K052109_REFRESH_HZ * (K052109_TOTAL_LINES as f64);
        let main_per_line = (MAIN_CLOCK_HZ * speed) / line_hz;
        let sound_per_line = SOUND_CLOCK_HZ / line_hz;
        let ym_per_line = YM_SAMPLE_RATE / line_hz;

        for line in 0..K052109_TOTAL_LINES {
            self.main.k051960.tick_busy();
            if line == K052109_VBLANK_LINE {
                self.main.k051960.vblank_dma();
                if self.main.k052109.irq_enabled() {
                    self.main_cpu.set_irq(true);
                }
            }

            self.main_frac += main_per_line;
            while self.main_frac >= 1.0 {
                let cyc = self.main_cpu.step(&mut self.main);
                self.main_frac -= f64::from(cyc);
                if self.main.main_irq_clear {
                    self.main.main_irq_clear = false;
                    self.main_cpu.set_irq(false);
                }
                if self.main.sound_irq_trigger {
                    self.main.sound_irq_trigger = false;
                    self.sound.sound_latch = self.main.sound_latch;
                    self.sound.irq_pending = true;
                }
            }
            self.sound.sound_latch = self.main.sound_latch;

            self.sound_frac += sound_per_line;
            let z80_budget = self.sound_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().wrapping_add(z80_budget);
                self.sound_cpu.run(&mut self.sound, target);
            }

            self.ym_frac += ym_per_line;
            let ym_n = self.ym_frac.floor() as u32;
            if ym_n > 0 {
                self.ym_frac -= f64::from(ym_n);
                if render_audio {
                    for _ in 0..ym_n {
                        let (l, r) = self.sound.ym2151.step_sample();
                        let mono = (i32::from(l) + i32::from(r)).clamp(-32768, 32767) as i16;
                        self.ym_buf.push(mono);
                    }
                } else {
                    self.sound.ym2151.step_timers_only(ym_n);
                }
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.begin_frame(K052109_AUDIO_FRAMES);
            // MAME routes both YM2151 channels to mono at 0.60 each; compensate for forge-ym2151's >>2 scaling.
            self.mixer.mix_resampled_mono(&self.ym_buf, route(0.60, YM2151));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.main.work_ram.fill(0);
        self.main.palette.reset();
        self.main.k052109.reset();
        self.main.k051960.reset();
        self.main.rom_bank = 0;
        self.main.palette_selected = true;
        self.main.sound_latch = 0;
        self.main.sound_irq_trigger = false;
        self.main.main_irq_clear = false;

        self.sound.sound_ram.fill(0);
        self.sound.sound_latch = 0;
        self.sound.irq_pending = false;
        self.sound.ym2151.reset();

        self.main_cpu.reset(&mut self.main);
        self.sound_cpu.reset();
        self.mixer.reset();
        self.main_frac = 0.0;
        self.sound_frac = 0.0;
        self.ym_frac = 0.0;
        self.audio_out.clear();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.update_dips();
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BLKH", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);
            io.bytes(&mut self.main.work_ram);
            self.main.palette.state(io);
            self.main.k052109.state(io);
            self.main.k051960.state(io);
            self.main.rom_bank.state(io);
            self.main.palette_selected.state(io);
            self.main.sound_latch.state(io);
            self.main.sound_irq_trigger.state(io);
            self.main.main_irq_clear.state(io);

            io.bytes(&mut self.sound.sound_ram);
            self.sound.sound_latch.state(io);
            self.sound.irq_pending.state(io);
            self.sound.ym2151.state(io);

            self.main_frac.state(io);
            self.sound_frac.state(io);
            self.ym_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main.work_ram)
    }
}

/// Constructs a Konami Block Hole / Quarth driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(BlockhlDriver::new(rom_set, config)?))
}
