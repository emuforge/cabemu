//! Zilec / Jaleco Blue Print hardware driver (`blueprnt`, `blueprntj`, `saturnzi`, `grasspin`,
//! `unkzilec`).
//!
//! Hardware architecture derived from audited MAME `mame0289` `src/mame/jaleco/blueprnt.cpp`
//! (BSD-3-Clause; Nicola Salmoria):
//! - Main CPU: Z80 at 3.5 MHz (`7 MHz / 2`), VBLANK IRQ
//! - Audio CPU: Z80 at 1.25 MHz (`10 MHz / 8`), 240 Hz periodic IRQ (32V) + NMI on sound command
//! - Audio: AY-3-8910 #1 at 1.25 MHz (Port B = sound latch, Port A = DIP relay to main CPU) and
//!   AY-3-8910 #2 at 625 kHz (Port A/B = DILSW1/DILSW2)
//! - Video: 256x224 (`ROT270`, ~59.19 Hz), column-scrolled 8x8 2-priority tilemap (`SCAN_COLS_FLIP_X`),
//!   8x16 3bpp sprites, direct RGB + intensity palette.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{route, ssg};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

use super::common::{
    AyRunner, DecodedGfx, GfxLayout, frame_audio_samples, put_pixel, read_pad_with_stick,
    scale_cycles,
};

/// Driver identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "blueprnt";

const AUDIO_CLOCK_HZ: u64 = 1_250_000;
const AY1_CLOCK_HZ: u64 = 1_250_000;
const AY2_CLOCK_HZ: u64 = 625_000;
const REFRESH_HZ: f64 = 5_000_000.0 / (320.0 * 264.0);
const VIS_W: u32 = 256;
const VIS_H: u32 = 224;
const VIS_MIN_Y: i32 = 16;
const SLICES_PER_FRAME: usize = 16;
const MAIN_FRAME_CYCLES: u64 = 59_136;
const AUDIO_FRAME_CYCLES: u64 = 21_120;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    BluePrint,
    Saturn,
    Grasspin,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "saturnzi" => Self::Saturn,
            "grasspin" => Self::Grasspin,
            _ => Self::BluePrint,
        }
    }
}

/// Blue Print / Saturn / Grasspin arcade board state.
pub struct BluePrntDriver {
    desc: &'static RomSetDesc,
    variant: Variant,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    palette_rgb: [[u8; 4]; 0x208],
    bg_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    main_ram: [u8; 0x800],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    scrollram: [u8; 0x100],
    spriteram: [u8; 0x100],
    audio_ram: [u8; 0x400],

    soundlatch: u8,
    dipsw_latch: u8,
    gfx_bank: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    audio_irq_pending: bool,
    audio_nmi_pending: bool,
    free_play: bool,
    cpu_speed_percent: u32,
    main_cycle_carry: u64,
    audio_cycle_carry: u64,
    audio_frac: u64,

    ay1: AyRunner,
    ay2: AyRunner,
    mixer: AudioMixer,
    fb: Framebuffer,
}

/// Constructs a [`BluePrntDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let variant = Variant::from_shortname(rom_set.desc.shortname);
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x8000 {
        main_rom.resize(0x8000, 0xFF);
    }
    let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    if audio_rom.len() < 0x4000 {
        audio_rom.resize(0x4000, 0xFF);
    }

    // gfx1: 8x8 2bpp planar (RGN_FRAC(1,2), 0).
    let gfx1 = rom_set.require_region("gfx1")?;
    let bg_half_bits = (gfx1.len() / 2) * 8;
    let bg_layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &[bg_half_bits, 0],
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
        char_increment: 64,
    };
    let bg_gfx = DecodedGfx::decode_count(gfx1, &bg_layout, (gfx1.len() / 2) / 8);

    // gfx2: 8x16 3bpp planar (RGN_FRAC(2,3), RGN_FRAC(1,3), 0).
    let gfx2 = rom_set.require_region("gfx2")?;
    let third = gfx2.len() / 3;
    let spr_layout = GfxLayout {
        width: 8,
        height: 16,
        plane_offsets: &[third * 2 * 8, third * 8, 0],
        x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
        char_increment: 16 * 8,
    };
    let spr_gfx = DecodedGfx::decode_count(gfx2, &spr_layout, third / 16);

    // Direct RGB+intensity palette (520 entries).
    let mut palette_rgb = [[0, 0, 0, 0xFF]; 0x208];
    for (i, slot) in palette_rgb.iter_mut().enumerate() {
        let pen = if i < 0x200 {
            (((i & 0x100) >> 5)
                | if (i & 0x002) != 0 { (i & 0x0E0) >> 5 } else { 0 }
                | if (i & 0x001) != 0 { (i & 0x01C) >> 2 } else { 0 }) as u8
        } else {
            (i - 0x200) as u8
        };
        let level = if (pen & 0x08) != 0 { 0xBF } else { 0xFF };
        let r = if (pen & 1) != 0 { level } else { 0 };
        let g = if (pen & 4) != 0 { level } else { 0 };
        let b = if (pen & 2) != 0 { level } else { 0 };
        *slot = [r, g, b, 0xFF];
    }

    let mut drv = BluePrntDriver {
        desc: rom_set.desc,
        variant,
        main_rom,
        audio_rom,
        palette_rgb,
        bg_gfx,
        spr_gfx,
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        main_ram: [0; 0x800],
        videoram: [0; 0x400],
        colorram: [0; 0x400],
        scrollram: [0; 0x100],
        spriteram: [0; 0x100],
        audio_ram: [0; 0x400],
        soundlatch: 0,
        dipsw_latch: 0,
        gfx_bank: 0,
        flip_screen: false,
        main_irq_pending: false,
        audio_irq_pending: false,
        audio_nmi_pending: false,
        free_play: config.free_play,
        cpu_speed_percent: config.cpu_speed_percent,
        main_cycle_carry: 0,
        audio_cycle_carry: 0,
        audio_frac: 0,
        ay1: AyRunner::ay38910(AY1_CLOCK_HZ),
        ay2: AyRunner::ay38910(AY2_CLOCK_HZ),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
    };
    drv.reset();
    Ok(Box::new(drv))
}

struct MainBus<'a> {
    variant: Variant,
    main_rom: &'a [u8],
    main_ram: &'a mut [u8; 0x800],
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    scrollram: &'a mut [u8; 0x100],
    spriteram: &'a mut [u8; 0x100],
    soundlatch: &'a mut u8,
    dipsw_latch: u8,
    gfx_bank: &'a mut u8,
    flip_screen: &'a mut bool,
    irq_pending: &'a mut bool,
    audio_nmi_pending: &'a mut bool,
    p1: u8,
    p2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.main_ram[usize::from(addr - 0x8000)],
            0x9000..=0x97FF => self.videoram[usize::from(addr & 0x3FF)],
            0xA000..=0xA0FF => self.scrollram[usize::from(addr - 0xA000)],
            0xB000..=0xB0FF => self.spriteram[usize::from(addr - 0xB000)],
            0xC000 => self.p1,
            0xC001 => self.p2,
            0xC003 => match self.variant {
                Variant::Grasspin => (self.dipsw_latch & 0x7F) | 0x80,
                Variant::BluePrint | Variant::Saturn => self.dipsw_latch,
            },
            0xE000 => 0xFF, // watchdog reset
            0xF000..=0xF7FF => self.colorram[usize::from(addr & 0x3FF)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0x9000..=0x97FF => self.videoram[usize::from(addr & 0x3FF)] = val,
            0xA000..=0xA0FF => self.scrollram[usize::from(addr - 0xA000)] = val,
            0xB000..=0xB0FF => self.spriteram[usize::from(addr - 0xB000)] = val,
            0xC000 => {} // coin counters
            0xD000 => {
                *self.soundlatch = val;
                *self.audio_nmi_pending = true;
            }
            0xE000 => {
                *self.flip_screen = (!val & 0x02) != 0;
                *self.gfx_bank = (val & 0x04) >> 2;
            }
            0xF000..=0xF7FF => self.colorram[usize::from(addr & 0x3FF)] = val,
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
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

struct AudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    soundlatch: u8,
    dipsw_latch: &'a mut u8,
    dilsw1: u8,
    dilsw2: u8,
    irq_pending: &'a mut bool,
    ay1: &'a mut AyRunner,
    ay2: &'a mut AyRunner,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => {
                self.audio_rom.get(usize::from(addr & 0x0FFF)).copied().unwrap_or(0xFF)
            }
            0x2000..=0x3FFF => {
                self.audio_rom.get(0x2000 + usize::from(addr & 0x0FFF)).copied().unwrap_or(0xFF)
            }
            0x4000..=0x43FF => self.audio_ram[usize::from(addr - 0x4000)],
            0x6002 => {
                if self.ay1.addr == 15 {
                    self.soundlatch
                } else {
                    self.ay1.read_data()
                }
            }
            0x8002 => match self.ay2.addr {
                14 => self.dilsw1,
                15 => self.dilsw2,
                _ => self.ay2.read_data(),
            },
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x4000..=0x43FF => self.audio_ram[usize::from(addr - 0x4000)] = val,
            0x6000 => self.ay1.write_addr(val),
            0x6001 => {
                if self.ay1.addr == 14 {
                    *self.dipsw_latch = val;
                }
                self.ay1.write_data(val);
            }
            0x8000 => self.ay2.write_addr(val),
            0x8001 => self.ay2.write_data(val),
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _val: u8, _at: u64) -> u32 {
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

impl BluePrntDriver {
    fn build_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8) {
        let map_p = |idx: usize, is_p2: bool| -> u8 {
            let bits = read_pad_with_stick(input, idx);
            let mut v = 0u8;
            if input.pads[idx].has(ArcadePad::COIN) {
                v |= 0x01;
            }
            if input.pads[idx].has(ArcadePad::START) {
                v |= 0x02;
            }
            match self.variant {
                Variant::BluePrint => {
                    if is_p2 && (input.service_active || input.pads[0].has(ArcadePad::SERVICE)) {
                        v |= 0x04;
                    }
                }
                Variant::Saturn | Variant::Grasspin => {
                    if (bits & ArcadePad::BTN2) != 0 {
                        v |= 0x04;
                    }
                }
            }
            if (bits & ArcadePad::BTN1) != 0 {
                v |= 0x08;
            }
            if (bits & ArcadePad::LEFT) != 0 {
                v |= 0x10;
            }
            if (bits & ArcadePad::RIGHT) != 0 {
                v |= 0x20;
            }
            if (bits & ArcadePad::UP) != 0 {
                v |= 0x40;
            }
            if (bits & ArcadePad::DOWN) != 0 {
                v |= 0x80;
            }
            v
        };
        let p1 = map_p(0, false);
        let p2 = map_p(1, true);

        let (mut dilsw1, dilsw2) = match self.variant {
            Variant::BluePrint => (
                if input.dip_a != 0 { input.dip_a } else { 0xC3 },
                if input.dip_b != 0 { input.dip_b } else { 0xD5 },
            ),
            Variant::Saturn => (
                if input.dip_a != 0 { input.dip_a } else { 0x3D },
                if input.dip_b != 0 { input.dip_b } else { 0xFD },
            ),
            Variant::Grasspin => (
                if input.dip_a != 0 { input.dip_a } else { 0x7F },
                if input.dip_b != 0 { input.dip_b } else { 0x9F },
            ),
        };
        if self.free_play && self.variant == Variant::BluePrint {
            dilsw1 |= 0x08;
        }
        (p1, p2, dilsw1, dilsw2)
    }

    fn draw_tilemap(&mut self, category: u8) {
        let flip = self.flip_screen;
        for vy in 0..(VIS_H as i32) {
            let sy = VIS_MIN_Y + vy;
            let raw_y = if flip { 255 - sy } else { sy };
            for vx in 0..(VIS_W as i32) {
                let raw_x = if flip { 255 - vx } else { vx };
                let col = ((raw_x >> 3) & 31) as usize;
                let scroll_idx = if flip {
                    32usize.wrapping_sub(col) & 0xFF
                } else {
                    30usize.wrapping_sub(col) & 0xFF
                };
                let scrolly = i32::from(self.scrollram[scroll_idx]);
                let map_y = (raw_y + scrolly) & 0xFF;
                let row = ((map_y >> 3) & 31) as usize;
                let px = (raw_x & 7) as usize;
                let py = (map_y & 7) as usize;

                // TILEMAP_SCAN_COLS_FLIP_X: tile_index = (31 - col) * 32 + row.
                let tile_index = (31 - col) * 32 + row;
                let attr = self.colorram[tile_index];
                let cat = u8::from((attr & 0x80) != 0);
                if cat != category {
                    continue;
                }
                let prev_idx = if flip {
                    (tile_index + 32) & 0x3FF
                } else {
                    tile_index.wrapping_sub(32) & 0x3FF
                };
                let bank = (self.colorram[prev_idx] & 0x40) != 0;
                let mut code = usize::from(self.videoram[tile_index]);
                if bank {
                    code += usize::from(self.gfx_bank) * 0x100;
                }
                let color = usize::from(attr & 0x7F);
                let pixel = self.bg_gfx.pixel(code, px, py);
                if pixel == 0 {
                    continue;
                }
                let pen = color * 4 + usize::from(pixel);
                put_pixel(&mut self.fb, vx as u32, vy as u32, self.palette_rgb[pen & 0x1FF]);
            }
        }
    }

    fn draw_sprites(&mut self) {
        let mut flipy = false;
        for offs in (0..0x100).step_by(4) {
            let code = usize::from(self.spriteram[offs + 1]);
            let mut sx = i32::from(self.spriteram[offs + 3]);
            let mut sy = 240 - i32::from(self.spriteram[offs]);
            let mut flipx = (self.spriteram[offs + 2] & 0x40) != 0;
            let mut cur_flipy = flipy;

            if self.flip_screen {
                sx = 248 - sx;
                sy = 240 - sy;
                flipx = !flipx;
                cur_flipy = !cur_flipy;
            }

            let dst_x = sx + 2;
            let dst_y = sy - 1 - VIS_MIN_Y;
            let tile = self.spr_gfx.tile(code);
            for ty in 0..16i32 {
                let py = dst_y + ty;
                if !(0..VIS_H as i32).contains(&py) {
                    continue;
                }
                let row = if cur_flipy { 15 - ty } else { ty } as usize;
                for tx in 0..8i32 {
                    let px_x = dst_x + tx;
                    if !(0..VIS_W as i32).contains(&px_x) {
                        continue;
                    }
                    let col = if flipx { 7 - tx } else { tx } as usize;
                    let pixel = tile[row * 8 + col];
                    if pixel == 0 {
                        continue;
                    }
                    let pal = 0x200 + usize::from(pixel & 7);
                    put_pixel(&mut self.fb, px_x as u32, py as u32, self.palette_rgb[pal]);
                }
            }

            // Hardware quirk: flipy bit applies to the next sprite entry.
            flipy = (self.spriteram[offs + 2] & 0x80) != 0;
        }
    }

    fn render_video(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.draw_tilemap(0);
        self.draw_sprites();
        self.draw_tilemap(1);
    }
}

impl ArcadeDriver for BluePrntDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Zilec / Jaleco Blue Print: Z80 @ 3.5 MHz + Z80 @ 1.25 MHz, 2x AY-3-8910, 256x224 ROT270"
            .to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (p1, p2, dilsw1, dilsw2) = self.build_ports(input);
        let main_total = scale_cycles(MAIN_FRAME_CYCLES, self.cpu_speed_percent);
        let audio_total = AUDIO_FRAME_CYCLES;

        self.ay1.begin_frame();
        self.ay2.begin_frame();

        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;
        for slice in 0..SLICES_PER_FRAME {
            // Audio CPU receives 4 IRQs per frame (32V = 240 Hz).
            if slice % (SLICES_PER_FRAME / 4) == 0 {
                self.audio_irq_pending = true;
            }

            let next_main = (main_total * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let main_budget = next_main - prev_main;
            prev_main = next_main;

            let target_main =
                self.main_cpu.cycles() + main_budget.saturating_sub(self.main_cycle_carry);
            let mut main_bus = MainBus {
                variant: self.variant,
                main_rom: &self.main_rom,
                main_ram: &mut self.main_ram,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                scrollram: &mut self.scrollram,
                spriteram: &mut self.spriteram,
                soundlatch: &mut self.soundlatch,
                dipsw_latch: self.dipsw_latch,
                gfx_bank: &mut self.gfx_bank,
                flip_screen: &mut self.flip_screen,
                irq_pending: &mut self.main_irq_pending,
                audio_nmi_pending: &mut self.audio_nmi_pending,
                p1,
                p2,
            };
            self.main_cpu.run(&mut main_bus, target_main);
            self.main_cycle_carry = self.main_cpu.cycles().saturating_sub(target_main);

            if self.audio_nmi_pending {
                self.audio_nmi_pending = false;
                self.audio_cpu.nmi();
            }

            let next_audio = (audio_total * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = next_audio - prev_audio;
            prev_audio = next_audio;

            let audio_start = self.audio_cpu.cycles();
            let target_audio = audio_start + audio_budget.saturating_sub(self.audio_cycle_carry);
            let mut audio_bus = AudioBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                dipsw_latch: &mut self.dipsw_latch,
                dilsw1,
                dilsw2,
                irq_pending: &mut self.audio_irq_pending,
                ay1: &mut self.ay1,
                ay2: &mut self.ay2,
            };
            self.audio_cpu.run(&mut audio_bus, target_audio);
            self.audio_cycle_carry = self.audio_cpu.cycles().saturating_sub(target_audio);
            let audio_ran = self.audio_cpu.cycles().saturating_sub(audio_start).max(1);

            self.ay1.step_cpu_cycles(
                audio_ran,
                AUDIO_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay2.step_cpu_cycles(
                audio_ran,
                AUDIO_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
        }

        // VBLANK IRQ on main CPU.
        self.main_irq_pending = true;

        if render_video {
            self.render_video();
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay1.buf, route(0.25, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.ay2.buf, route(0.25, ssg(10_000.0)));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.main_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.scrollram.fill(0);
        self.spriteram.fill(0);
        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.dipsw_latch = 0;
        self.gfx_bank = 0;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.audio_irq_pending = false;
        self.audio_nmi_pending = false;
        self.main_cycle_carry = 0;
        self.audio_cycle_carry = 0;
        self.audio_frac = 0;
        self.ay1.reset();
        self.ay2.reset();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.free_play = config.free_play;
        self.cpu_speed_percent = config.cpu_speed_percent;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"BLPR", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main_ram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.scrollram.state(io);
            self.spriteram.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.dipsw_latch.state(io);
            self.gfx_bank.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.audio_irq_pending.state(io);
            self.audio_nmi_pending.state(io);
            self.main_cycle_carry.state(io);
            self.audio_cycle_carry.state(io);
            self.audio_frac.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.mixer.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.main_ram)
    }
}
