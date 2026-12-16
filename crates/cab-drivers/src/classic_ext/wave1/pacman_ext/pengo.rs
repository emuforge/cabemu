//! Sega Pengo (`pengo`) arcade board driver, covering all 10 sets in MAME `pengo.cpp`:
//! - Unencrypted Sega Pengo (`pengo`, `pengoj`)
//! - Sega 315-5010 encrypted Z80 (`pengoa`, `pengob`, `pengoc`, `pengoja`)
//! - Sega 315-5007 encrypted Z80 (`pengojb`, `pengojbl`, `penta`)
//! - Jr. Pac-Man bootleg on Pengo hardware (`jrpacmbl`)
//!
//! Hardware architecture (audited MAME `mame0289` `src/mame/pacman/pengo.cpp`, `pacman_v.cpp`,
//! `src/devices/machine/segacrpt_device.cpp`, `BSD-3-Clause`):
//! - CPU: Zilog Z80 at `3.072 MHz` (`18.432 MHz / 6`), `~60.606061 Hz` (`50,688` cycles/frame),
//!   VBLANK IM 1 interrupt gated by latch bit `0x9040`.
//! - Video: `288 x 224` (`36 x 28` tiles, `Orientation::Rotate90`), two 256-tile / 64-sprite
//!   GFX banks, two 16-color palette banks, two 32-entry color lookup banks, 8 hardware sprites
//!   with zero X-offset hack (`xoffsethack = 0`).
//! - Audio: 3-voice Namco WSG clocked at native `96,000 Hz` (`1,584` ticks/frame), resampled
//!   via [`cab_sched::AudioMixer::mix_resampled_mono`].

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus, Cpu};

use super::common::{
    SAMPLES_PER_FRAME, SpriteRenderParams, WsgRunner, Z80_CYCLES_PER_FRAME, Z80_VBLANK_CYCLES,
    assemble_region, decode_color_lut, decode_namco_32_rgb, decode_tiles_and_sprites,
    render_jrpacman_tilemap, render_pacman_sprites, render_standard_tilemap,
};
use super::decrypt::{decode_pengo_315_5007, decode_pengo_315_5010};
use super::manifests_pengo_jr::PENGO_JR_PLANS;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Sega Pengo hardware.
pub const DRIVER_ID: &str = "pengo";

/// Hardware encryption and memory-map variant of a Pengo board set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PengoVariant {
    /// Unencrypted Sega Pengo (`pengo`, `pengoj`).
    Unencrypted,
    /// Sega `315-5010` encrypted Z80 (`pengoa`, `pengob`, `pengoc`, `pengoja`).
    Sega315_5010,
    /// Sega `315-5007` encrypted Z80 (`pengojb`, `pengojbl`, `penta`).
    Sega315_5007,
    /// Jr. Pac-Man bootleg on unencrypted Pengo hardware (`jrpacmbl`).
    JrPacmbl,
}

/// Classifies a Pengo family shortname into its [`PengoVariant`].
#[must_use]
pub fn variant_for_shortname(shortname: &str) -> PengoVariant {
    match shortname {
        "pengoa" | "pengob" | "pengoc" | "pengoja" => PengoVariant::Sega315_5010,
        "pengojb" | "pengojbl" | "penta" => PengoVariant::Sega315_5007,
        "jrpacmbl" => PengoVariant::JrPacmbl,
        _ => PengoVariant::Unencrypted,
    }
}

struct PengoBus<'a> {
    variant: PengoVariant,
    rom_opcodes: &'a [u8],
    rom_data: &'a [u8],
    vram: &'a mut [u8; 0x0800],
    work_ram: &'a mut [u8; 0x0800],
    spriteram2: &'a mut [u8; 0x0010],
    wsg: &'a mut WsgRunner,
    irq_enable: &'a mut bool,
    irq_pending: &'a mut bool,
    flip_screen: &'a mut bool,
    palettebank: &'a mut u8,
    colortablebank: &'a mut u8,
    charbank: &'a mut u8,
    spritebank: &'a mut u8,
    bgpriority: &'a mut u8,
    scroll: &'a mut u8,
    in0: u8,
    in1: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus for PengoBus<'_> {
    fn fetch(&mut self, address: u16, at: u64) -> u8 {
        if address < 0x8000 {
            return self.rom_opcodes.get(usize::from(address)).copied().unwrap_or(0xFF);
        }
        self.read(address, at)
    }

    fn read(&mut self, address: u16, _at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.rom_data.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.vram[usize::from(address - 0x8000)],
            0x8800..=0x8FFF => self.work_ram[usize::from(address - 0x8800)],
            0x9000..=0x903F => {
                if self.variant == PengoVariant::JrPacmbl {
                    0xFF
                } else {
                    self.dsw2
                }
            }
            0x9040..=0x907F => self.dsw1,
            0x9080..=0x90BF => self.in1,
            0x90C0..=0x90FF => self.in0,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.vram[usize::from(address - 0x8000)] = value,
            0x8800..=0x8FFF => self.work_ram[usize::from(address - 0x8800)] = value,
            0x9000..=0x901F => self.wsg.write_reg(usize::from(address - 0x9000), value, at),
            0x9020..=0x902F => self.spriteram2[usize::from(address - 0x9020)] = value,
            0x9030 if self.variant == PengoVariant::JrPacmbl => {
                *self.scroll = value;
            }
            0x9040..=0x9047 => {
                let bit = value & 1;
                match address & 7 {
                    0 => {
                        *self.irq_enable = bit != 0;
                        if !*self.irq_enable {
                            *self.irq_pending = false;
                        }
                    }
                    1 => self.wsg.set_enabled(bit != 0, at),
                    2 => *self.palettebank = bit,
                    3 => *self.flip_screen = bit != 0,
                    4 => {
                        if self.variant == PengoVariant::JrPacmbl {
                            *self.bgpriority = bit;
                        }
                    }
                    5 => {
                        if self.variant == PengoVariant::JrPacmbl {
                            *self.spritebank = bit;
                        }
                    }
                    6 => *self.colortablebank = bit,
                    7 => {
                        if self.variant == PengoVariant::JrPacmbl {
                            *self.charbank = bit;
                        } else {
                            *self.charbank = bit;
                            *self.spritebank = bit;
                        }
                    }
                    _ => {}
                }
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
        *self.irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Sega Pengo arcade board driver (`pengo` and clones + `jrpacmbl`).
pub struct PengoDriver {
    desc: &'static RomSetDesc,
    variant: PengoVariant,
    rom_opcodes: Vec<u8>,
    rom_data: Vec<u8>,
    tiles: Vec<[u8; 64]>,
    sprites: Vec<[u8; 256]>,
    palette_32: [[u8; 4]; 32],
    color_lut: [u8; 256],
    cpu: Cpu,
    /// `0x8000..=0x87FF`: VRAM (`0x000..0x400`) + CRAM (`0x400..0x800`) on Pengo,
    /// or unified 2 KB scrolling VRAM on `jrpacmbl`.
    vram: [u8; 0x0800],
    /// `0x8800..=0x8FFF`: Work RAM + spriteram at `0x07F0..0x0800`.
    work_ram: [u8; 0x0800],
    spriteram2: [u8; 0x0010],
    wsg: WsgRunner,
    irq_enable: bool,
    irq_pending: bool,
    flip_screen: bool,
    palettebank: u8,
    colortablebank: u8,
    charbank: u8,
    spritebank: u8,
    bgpriority: u8,
    scroll: u8,
    /// Edge-triggered coin impulse timers (Pengo requires 2..=9 frame coin low pulses).
    prev_coin: [bool; 2],
    coin_timer: [u8; 2],
    fb: Framebuffer,
    mixer: AudioMixer,
    config: DriverConfig,
}

impl PengoDriver {
    /// Creates a new Sega Pengo board driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if required ROM regions (`maincpu`, `gfx1`, `proms`, `namco`) are missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let raw_main = assemble_region(rom_set, PENGO_JR_PLANS, "maincpu")?;
        let gfx1 = assemble_region(rom_set, PENGO_JR_PLANS, "gfx1")?;
        let proms = assemble_region(rom_set, PENGO_JR_PLANS, "proms")?;
        let namco = assemble_region(rom_set, PENGO_JR_PLANS, "namco")?;

        let variant = variant_for_shortname(rom_set.desc.shortname);
        let (rom_opcodes, rom_data) = match variant {
            PengoVariant::Unencrypted | PengoVariant::JrPacmbl => (raw_main.clone(), raw_main),
            PengoVariant::Sega315_5010 => decode_pengo_315_5010(&raw_main),
            PengoVariant::Sega315_5007 => decode_pengo_315_5007(&raw_main),
        };

        let (tiles, sprites) = decode_tiles_and_sprites(&gfx1);
        let palette_32 = decode_namco_32_rgb(&proms);
        let color_lut = decode_color_lut(&proms);

        Ok(Self {
            desc: rom_set.desc,
            variant,
            rom_opcodes,
            rom_data,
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
            flip_screen: false,
            palettebank: 0,
            colortablebank: 0,
            charbank: 0,
            spritebank: 0,
            bgpriority: 0,
            scroll: 0,
            prev_coin: [false; 2],
            coin_timer: [0; 2],
            fb: Framebuffer::new(288, 224),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            config: *config,
        })
    }

    fn build_inputs(&mut self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let ax1 = input.axes[0];
        let ax2 = input.axes[1];

        let p1_up = p1.has(ArcadePad::UP) || ax1[1] > 12_000;
        let p1_down = p1.has(ArcadePad::DOWN) || ax1[1] < -12_000;
        let p1_left = p1.has(ArcadePad::LEFT) || ax1[0] < -12_000;
        let p1_right = p1.has(ArcadePad::RIGHT) || ax1[0] > 12_000;
        let p1_btn = p1.has(ArcadePad::BTN1) || p1.has(ArcadePad::BTN2);

        let p2_up = p2.has(ArcadePad::UP) || ax2[1] > 12_000;
        let p2_down = p2.has(ArcadePad::DOWN) || ax2[1] < -12_000;
        let p2_left = p2.has(ArcadePad::LEFT) || ax2[0] < -12_000;
        let p2_right = p2.has(ArcadePad::RIGHT) || ax2[0] > 12_000;
        let p2_btn = p2.has(ArcadePad::BTN1) || p2.has(ArcadePad::BTN2);

        // Edge-triggered 4-frame coin pulse for Pengo (2..=9 frame self-test window).
        let coin_now = [p1.has(ArcadePad::COIN), p2.has(ArcadePad::COIN)];
        let mut coin_active = [false; 2];
        for i in 0..2 {
            if self.variant == PengoVariant::JrPacmbl {
                coin_active[i] = coin_now[i];
            } else {
                if coin_now[i] && !self.prev_coin[i] {
                    self.coin_timer[i] = 4;
                }
                self.prev_coin[i] = coin_now[i];
                if self.coin_timer[i] > 0 {
                    coin_active[i] = true;
                    self.coin_timer[i] -= 1;
                }
            }
        }

        // Active-LOW IN0: 0=UP, 1=DOWN, 2=LEFT, 3=RIGHT, 4=COIN1, 5=COIN2, 6=COIN3/SERVICE, 7=BTN1
        let mut in0 = 0xFFu8;
        if p1_up {
            in0 &= !0x01;
        }
        if p1_down {
            in0 &= !0x02;
        }
        if p1_left {
            in0 &= !0x04;
        }
        if p1_right {
            in0 &= !0x08;
        }
        if coin_active[0] {
            in0 &= !0x10;
        }
        if coin_active[1] {
            in0 &= !0x20;
        }
        if p1.has(ArcadePad::SERVICE) {
            in0 &= !0x40;
        }
        if p1_btn && self.variant != PengoVariant::JrPacmbl {
            in0 &= !0x80;
        }

        // Active-LOW IN1: 0..3=P2 stick, 4=SERVICE/TEST, 5=START1, 6=START2, 7=P2 BTN1
        let mut in1 = 0xFFu8;
        if p2_up {
            in1 &= !0x01;
        }
        if p2_down {
            in1 &= !0x02;
        }
        if p2_left {
            in1 &= !0x04;
        }
        if p2_right {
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
        if p2_btn && self.variant != PengoVariant::JrPacmbl {
            in1 &= !0x80;
        }

        if self.variant == PengoVariant::JrPacmbl {
            let mut dsw = if self.config.dip_a != 0 { self.config.dip_a } else { 0xC9 };
            if self.config.free_play {
                dsw &= !0x03;
            }
            (in0, in1, dsw, 0xFF)
        } else {
            // Pengo DSW1 default: Bonus=30000(0x00), DemoSounds=On(0x00), Upright(0x00),
            // Lives=3(0x10), RackTest=Off(0x20), Difficulty=Medium(0x80) => 0xB0.
            let dsw1 = if self.config.dip_a != 0 { self.config.dip_a } else { 0xB0 };
            // Pengo DSW2 default: Coin A = 1C/1C (0x0C), Coin B = 1C/1C (0xC0) => 0xCC.
            let dsw2 = if self.config.dip_b != 0 { self.config.dip_b } else { 0xCC };
            (in0, in1, dsw1, dsw2)
        }
    }

    fn render_video(&mut self) {
        let mut spr1 = [0u8; 16];
        spr1.copy_from_slice(&self.work_ram[0x07F0..0x0800]);
        let spr_params = SpriteRenderParams {
            spritebank: self.spritebank,
            colortablebank: self.colortablebank,
            palettebank: self.palettebank,
            xoffsethack: if self.variant == PengoVariant::JrPacmbl { 1 } else { 0 },
            inv_spr: false,
            clip_x: (16, 272),
        };

        if self.variant == PengoVariant::JrPacmbl {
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
        } else {
            let mut vram_lo = [0u8; 0x0400];
            let mut cram_hi = [0u8; 0x0400];
            vram_lo.copy_from_slice(&self.vram[0x0000..0x0400]);
            cram_hi.copy_from_slice(&self.vram[0x0400..0x0800]);
            render_standard_tilemap(
                &mut self.fb,
                &vram_lo,
                &cram_hi,
                &self.tiles,
                &self.palette_32,
                &self.color_lut,
                self.charbank,
                self.colortablebank,
                self.palettebank,
                self.flip_screen,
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

/// Registry constructor for [`PengoDriver`].
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(PengoDriver::new(rom_set, config)?))
}

impl ArcadeDriver for PengoDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let board = match self.variant {
            PengoVariant::Unencrypted => "Sega Pengo (unencrypted Z80)",
            PengoVariant::Sega315_5010 => "Sega Pengo (315-5010 encrypted Z80)",
            PengoVariant::Sega315_5007 => "Sega Pengo (315-5007 encrypted Z80)",
            PengoVariant::JrPacmbl => "Jr. Pac-Man (Pengo bootleg hardware)",
        };
        format!("{board} @ 3.072 MHz, Namco WSG 96 kHz, 288x224 Rotate90")
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in0, in1, dsw1, dsw2) = self.build_inputs(input);
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let vblank_at = (Z80_VBLANK_CYCLES * speed) / 100;
        let frame_total = (Z80_CYCLES_PER_FRAME * speed) / 100;
        // Frames start on the board's clock (see `pacman`): not where the CPU's last run ended.
        let start = self.cpu.cycles() / frame_total * frame_total;

        self.wsg.begin_frame(start);

        {
            let mut bus = PengoBus {
                variant: self.variant,
                rom_opcodes: &self.rom_opcodes,
                rom_data: &self.rom_data,
                vram: &mut self.vram,
                work_ram: &mut self.work_ram,
                spriteram2: &mut self.spriteram2,
                wsg: &mut self.wsg,
                irq_enable: &mut self.irq_enable,
                irq_pending: &mut self.irq_pending,
                flip_screen: &mut self.flip_screen,
                palettebank: &mut self.palettebank,
                colortablebank: &mut self.colortablebank,
                charbank: &mut self.charbank,
                spritebank: &mut self.spritebank,
                bgpriority: &mut self.bgpriority,
                scroll: &mut self.scroll,
                in0,
                in1,
                dsw1,
                dsw2,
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
        self.flip_screen = false;
        self.palettebank = 0;
        self.colortablebank = 0;
        self.charbank = 0;
        self.spritebank = 0;
        self.bgpriority = 0;
        self.scroll = 0;
        self.prev_coin = [false; 2];
        self.coin_timer = [0; 2];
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
        240
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PENG", 1, |io, _| {
            self.cpu.state(io);
            self.vram.state(io);
            self.work_ram.state(io);
            self.spriteram2.state(io);
            self.wsg.state(io);
            self.irq_enable.state(io);
            self.irq_pending.state(io);
            self.flip_screen.state(io);
            self.palettebank.state(io);
            self.colortablebank.state(io);
            self.charbank.state(io);
            self.spritebank.state(io);
            self.bgpriority.state(io);
            self.scroll.state(io);
            self.prev_coin.state(io);
            self.coin_timer.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}
