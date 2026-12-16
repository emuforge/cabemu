//! Bally/Midway Jr. Pac-Man (`jrpacman`) arcade board driver (`jrpacman`, `jrpacmanf`).
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/pacman/jrpacman.cpp`, `pacman_v.cpp`,
//! `BSD-3-Clause`):
//! - CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `~60.606061 Hz` (`50,688` cycles/frame),
//!   VBLANK IM 2 interrupt with vector latched via Z80 `OUT (0x00), A` and gated by `0x5000`.
//! - ROM: 40 KB (`0x0000..=0x3FFF` and `0x8000..=0xDFFF`) decrypted by the PAL XOR table.
//! - Video: `288 x 224` (`36 x 28` visible window into a `36 x 54` scrolling playfield with
//!   static status columns `0..2` and `34..36`), 2 KB unified VRAM/CRAM (`0x4000..=0x47FF`),
//!   2 GFX banks, 2 palette banks, 2 color lookup banks, background-over-sprite priority latch
//!   (`0x5073`), 8 hardware sprites (`xoffsethack = 1`), and two nibble-merged palette PROMs.
//! - Audio: 3-voice Namco WSG clocked at native `96,000 Hz` (`1,584` ticks/frame), resampled
//!   via [`cab_sched::AudioMixer::mix_resampled_mono`].

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::common::{
    SAMPLES_PER_FRAME, SpriteRenderParams, WsgRunner, Z80_CYCLES_PER_FRAME, Z80_VBLANK_CYCLES,
    assemble_region, decode_color_lut, decode_namco_32_rgb, decode_tiles_and_sprites,
    render_jrpacman_tilemap, render_pacman_sprites,
};
use super::decrypt::init_jrpacman;
use super::manifests_pengo_jr::PENGO_JR_PLANS;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Bally/Midway Jr. Pac-Man hardware.
pub const DRIVER_ID: &str = "jrpacman";

struct JrPacmanBus<'a> {
    rom: &'a [u8],
    vram: &'a mut [u8; 0x0800],
    work_ram: &'a mut [u8; 0x0800],
    spriteram2: &'a mut [u8; 0x0010],
    wsg: &'a mut WsgRunner,
    irq_enable: &'a mut bool,
    irq_pending: &'a mut bool,
    irq_vector: &'a mut u8,
    flip_screen: &'a mut bool,
    palettebank: &'a mut u8,
    colortablebank: &'a mut u8,
    bgpriority: &'a mut u8,
    charbank: &'a mut u8,
    spritebank: &'a mut u8,
    scroll: &'a mut u8,
    in0: u8,
    in1: u8,
    dsw1: u8,
}

impl Bus for JrPacmanBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x3FFF | 0x8000..=0xDFFF => {
                self.rom.get(usize::from(address)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x47FF => self.vram[usize::from(address - 0x4000)],
            0x4800..=0x4FFF => self.work_ram[usize::from(address - 0x4800)],
            0x5000..=0x503F => self.in0,
            0x5040..=0x507F => self.in1,
            0x5080..=0x50BF => self.dsw1,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x4000..=0x47FF => self.vram[usize::from(address - 0x4000)] = value,
            0x4800..=0x4FFF => self.work_ram[usize::from(address - 0x4800)] = value,
            0x5000..=0x5007 => {
                let bit = value & 1;
                match address & 7 {
                    0 => {
                        *self.irq_enable = bit != 0;
                        if !*self.irq_enable {
                            *self.irq_pending = false;
                        }
                    }
                    1 => self.wsg.set_enabled(bit != 0, at),
                    3 => *self.flip_screen = bit != 0,
                    _ => {}
                }
            }
            0x5040..=0x505F => self.wsg.write_reg(usize::from(address - 0x5040), value, at),
            0x5060..=0x506F => self.spriteram2[usize::from(address - 0x5060)] = value,
            0x5070..=0x5077 => {
                let bit = value & 1;
                match address & 7 {
                    0 => *self.palettebank = bit,
                    1 => *self.colortablebank = bit,
                    3 => *self.bgpriority = bit,
                    4 => *self.charbank = bit,
                    5 => *self.spritebank = bit,
                    _ => {}
                }
            }
            0x5080 => *self.scroll = value,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0 {
            *self.irq_vector = value;
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        *self.irq_vector
    }
}

/// Bally/Midway Jr. Pac-Man arcade board driver.
pub struct JrPacmanDriver {
    desc: &'static RomSetDesc,
    rom: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette_32: [[u8; 4]; 32],
    color_lut: [u8; 256],
    cpu: Cpu,
    vram: [u8; 0x0800],
    /// `0x4800..=0x4FFF`: Work RAM + spriteram at `0x07F0..0x0800`.
    work_ram: [u8; 0x0800],
    spriteram2: [u8; 0x0010],
    wsg: WsgRunner,
    irq_enable: bool,
    irq_pending: bool,
    irq_vector: u8,
    flip_screen: bool,
    palettebank: u8,
    colortablebank: u8,
    bgpriority: u8,
    charbank: u8,
    spritebank: u8,
    scroll: u8,
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl JrPacmanDriver {
    /// Creates a new Jr. Pac-Man driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`, `proms`, `namco`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut rom = assemble_region(rom_set, PENGO_JR_PLANS, "maincpu")?;
        if rom.len() < 0x10000 {
            rom.resize(0x10000, 0xFF);
        }
        init_jrpacman(&mut rom);

        let gfx1 = assemble_region(rom_set, PENGO_JR_PLANS, "gfx1")?;
        let proms = assemble_region(rom_set, PENGO_JR_PLANS, "proms")?;
        let namco = assemble_region(rom_set, PENGO_JR_PLANS, "namco")?;

        let (tiles, sprites) = decode_tiles_and_sprites(&gfx1);
        let palette_32 = decode_namco_32_rgb(&proms);
        let color_lut = decode_color_lut(&proms);

        Ok(Self {
            desc: rom_set.desc,
            rom,
            tiles,
            sprites,
            palette_32,
            color_lut,
            cpu: crate::z80::power_on(),
            vram: [0; 0x0800],
            work_ram: [0; 0x0800],
            spriteram2: [0; 0x0010],
            wsg: WsgRunner::new(&namco),
            irq_enable: false,
            irq_pending: false,
            irq_vector: 0,
            flip_screen: false,
            palettebank: 0,
            colortablebank: 0,
            bgpriority: 0,
            charbank: 0,
            spritebank: 0,
            scroll: 0,
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        })
    }

    fn build_inputs(&self, input: &FrameInput) -> (u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let ax1 = input.axes[0];
        let ax2 = input.axes[1];

        let mut in0 = 0xFFu8;
        if p1.has(ArcadePad::UP) || ax1[1] > 12_000 {
            in0 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) || ax1[0] < -12_000 {
            in0 &= !0x02;
        }
        if p1.has(ArcadePad::RIGHT) || ax1[0] > 12_000 {
            in0 &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) || ax1[1] < -12_000 {
            in0 &= !0x08;
        }
        if p1.has(ArcadePad::COIN) {
            in0 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            in0 &= !0x40;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x80;
        }

        let mut in1 = 0xFFu8;
        if p2.has(ArcadePad::UP) || ax2[1] > 12_000 {
            in1 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) || ax2[0] < -12_000 {
            in1 &= !0x02;
        }
        if p2.has(ArcadePad::RIGHT) || ax2[0] > 12_000 {
            in1 &= !0x04;
        }
        if p2.has(ArcadePad::DOWN) || ax2[1] < -12_000 {
            in1 &= !0x08;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            in1 &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            in1 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            in1 &= !0x40;
        }

        let mut dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xC9 };
        if self.config.free_play {
            dsw1 &= !0x03;
        }
        (in0, in1, dsw1)
    }

    fn render_video(&mut self) {
        let mut spr1 = [0u8; 16];
        spr1.copy_from_slice(&self.work_ram[0x07F0..0x0800]);
        let spr_params = SpriteRenderParams {
            spritebank: self.spritebank,
            colortablebank: self.colortablebank,
            palettebank: self.palettebank,
            xoffsethack: 1,
            inv_spr: false,
            clip_x: (16, 272),
        };

        if self.bgpriority != 0 {
            let bg = self.palette_32[0];
            for px in self.fb.rgba_mut().as_chunks_mut::<4>().0 {
                px.copy_from_slice(&bg);
            }
            render_pacman_sprites(
                &mut self.fb,
                &spr1,
                &self.spriteram2,
                &self.sprites,
                &self.palette_32,
                &self.color_lut,
                spr_params,
            );
            render_jrpacman_tilemap(
                &mut self.fb,
                &self.vram,
                &self.tiles,
                &self.palette_32,
                &self.color_lut,
                self.charbank,
                self.colortablebank,
                self.palettebank,
                self.scroll,
                self.flip_screen,
                true,
            );
        } else {
            render_jrpacman_tilemap(
                &mut self.fb,
                &self.vram,
                &self.tiles,
                &self.palette_32,
                &self.color_lut,
                self.charbank,
                self.colortablebank,
                self.palettebank,
                self.scroll,
                self.flip_screen,
                false,
            );
            render_pacman_sprites(
                &mut self.fb,
                &spr1,
                &self.spriteram2,
                &self.sprites,
                &self.palette_32,
                &self.color_lut,
                spr_params,
            );
        }
    }
}

/// Registry constructor for [`JrPacmanDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(JrPacmanDriver::new(rom_set, config)?))
}

impl ArcadeDriver for JrPacmanDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Bally/Midway Jr. Pac-Man (Z80 @ 3.072 MHz, scrolling playfield, Namco WSG 96 kHz, 288x224 Rotate90)".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, dsw1) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let vblank_at = (Z80_VBLANK_CYCLES * speed) / 100;
        let frame_total = (Z80_CYCLES_PER_FRAME * speed) / 100;
        // Frames start on the board's clock (see `pacman`): not where the CPU's last run ended.
        let start = self.cpu.cycles() / frame_total * frame_total;

        self.wsg.begin_frame(start);

        {
            let mut bus = JrPacmanBus {
                rom: &self.rom,
                vram: &mut self.vram,
                work_ram: &mut self.work_ram,
                spriteram2: &mut self.spriteram2,
                wsg: &mut self.wsg,
                irq_enable: &mut self.irq_enable,
                irq_pending: &mut self.irq_pending,
                irq_vector: &mut self.irq_vector,
                flip_screen: &mut self.flip_screen,
                palettebank: &mut self.palettebank,
                colortablebank: &mut self.colortablebank,
                bgpriority: &mut self.bgpriority,
                charbank: &mut self.charbank,
                spritebank: &mut self.spritebank,
                scroll: &mut self.scroll,
                in0,
                in1,
                dsw1,
            };

            self.cpu.run(&mut bus, start + vblank_at);
            if *bus.irq_enable {
                *bus.irq_pending = true;
            }
            self.cpu.run(&mut bus, start + frame_total);
        }

        if render_video {
            self.render_video();
        }
        let end = self.cpu.cycles();
        if render_audio {
            self.mixer.begin_frame(SAMPLES_PER_FRAME);
            self.wsg.finish_frame(end, &mut self.mixer, true);
            let _ = self.mixer.finish_frame(true);
        } else {
            self.wsg.finish_frame(end, &mut self.mixer, false);
            self.mixer.begin_frame(0);
            let _ = self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = crate::z80::power_on();
        self.vram.fill(0);
        self.work_ram.fill(0);
        self.spriteram2.fill(0);
        self.wsg.reset();
        self.irq_enable = false;
        self.irq_pending = false;
        self.irq_vector = 0;
        self.flip_screen = false;
        self.palettebank = 0;
        self.colortablebank = 0;
        self.bgpriority = 0;
        self.charbank = 0;
        self.spritebank = 0;
        self.scroll = 0;
        self.mixer.reset();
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

    fn fast_boot_frames(&self) -> usize {
        300
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"JRPM", 1, |io, _| {
            self.cpu.state(io);
            self.vram.state(io);
            self.work_ram.state(io);
            self.spriteram2.state(io);
            self.wsg.state(io);
            self.irq_enable.state(io);
            self.irq_pending.state(io);
            self.irq_vector.state(io);
            self.flip_screen.state(io);
            self.palettebank.state(io);
            self.colortablebank.state(io);
            self.bgpriority.state(io);
            self.charbank.state(io);
            self.spritebank.state(io);
            self.scroll.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
