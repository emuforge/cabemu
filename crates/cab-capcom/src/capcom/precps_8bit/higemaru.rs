//! Capcom Pirate Ship Higemaru (`higemaru`, 1984) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/capcom/higemaru.cpp`,
//! BSD-3-Clause, copyright Mirko Buffoni):
//! - Single CPU: Zilog Z80 @ 3.000 MHz (`12 MHz / 4`), IM 0 scanline interrupts from `irqprom`
//!   (`RST 08h` at scanline 109, `RST 10h` at scanline 240).
//! - Sound: 2x AY-3-8910 @ 1.500 MHz (`12 MHz / 8`), memory-mapped at `0xC801..=0xC804`.
//! - Video: 256x224 visible (`0..256, 16..240` of 384x262 raster @ 59.637 Hz), 32x32 8x8 BG
//!   tilemap with per-tile X/Y flip, 24 16x16 sprites (`0xD880..=0xD9FF`, 16-byte stride),
//!   32-entry resistor-weighted `BBGGGRRR` PROM palette + char & sprite CLUT PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SSG_8000, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{DecodedGfx, GfxLayout, LineGrid, scale_cycles};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "higemaru";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 224;
const VIS_Y0: i32 = 16;
const TOTAL_SCANLINES: usize = 262;
const VBLANK_LINE: u32 = 240;
const CYCLES_PER_LINE: u64 = 192; // 3 MHz / 6 MHz * 384 pixels
const AY_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 262.0);
const REFRESH_HZ_MILLI: u64 = 59_637;

/// Registry constructor for the Pirate Ship Higemaru arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(HigemaruBoard::new(rom_set, config)?))
}

fn build_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(32);
    for i in 0..32 {
        let v = proms.get(i).copied().unwrap_or(0);
        let r = 0x21 * (v & 1) + 0x47 * ((v >> 1) & 1) + 0x97 * ((v >> 2) & 1);
        let g = 0x21 * ((v >> 3) & 1) + 0x47 * ((v >> 4) & 1) + 0x97 * ((v >> 5) & 1);
        let b = 0x47 * ((v >> 6) & 1) + 0x97 * ((v >> 7) & 1);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    const X_OFF: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
    const Y_OFF: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];
    const PLANES: [usize; 2] = [4, 0];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &PLANES,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 16 * 8,
    };
    let total = rom.len() / 16;
    DecodedGfx::decode_count(rom, &layout, total)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() / 2) * 8;
    let planes = [half + 4, half, 4, 0];
    const X_OFF: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
    const Y_OFF: [usize; 16] =
        [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 64 * 8,
    };
    let total = (rom.len() / 2) / 64;
    DecodedGfx::decode_count(rom, &layout, total)
}

struct MainBus<'a> {
    rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x180],
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    flip_screen: &'a mut bool,
    irq_pending: &'a mut bool,
    irq_vector: u8,
    in_p1: u8,
    in_p2: u8,
    in_system: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000 => self.in_p1,
            0xC001 => self.in_p2,
            0xC002 => self.in_system,
            0xC003 => self.dsw1,
            0xC004 => self.dsw2,
            0xD000..=0xD3FF => self.videoram[usize::from(addr - 0xD000)],
            0xD400..=0xD7FF => self.colorram[usize::from(addr - 0xD400)],
            0xD880..=0xD9FF => self.spriteram[usize::from(addr - 0xD880)],
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC800 => {
                *self.flip_screen = (val & 0x80) != 0;
            }
            0xC801 => *self.ay1_addr = val & 0x0F,
            0xC802 => self.ay1.write(*self.ay1_addr, val),
            0xC803 => *self.ay2_addr = val & 0x0F,
            0xC804 => self.ay2.write(*self.ay2_addr, val),
            0xD000..=0xD3FF => self.videoram[usize::from(addr - 0xD000)] = val,
            0xD400..=0xD7FF => self.colorram[usize::from(addr - 0xD400)] = val,
            0xD880..=0xD9FF => self.spriteram[usize::from(addr - 0xD880)] = val,
            0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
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
        self.irq_vector
    }
}

/// Emulated Capcom Pirate Ship Higemaru arcade board.
pub struct HigemaruBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    irqprom: [u8; 0x100],
    palette: Palette,
    char_clut: [u8; 0x80],
    spr_clut: [u8; 0x100],
    chars: DecodedGfx,
    sprites: DecodedGfx,

    // CPU, RAM, and sound state.
    cpu: Z80Cpu,
    work_ram: [u8; 0x1000],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    spriteram: [u8; 0x180],
    flip_screen: bool,
    irq_pending: bool,
    irq_vector: u8,

    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    ay_clock_accum: u64,
    sample_frac: u64,
    audio_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl HigemaruBoard {
    /// Creates a new Pirate Ship Higemaru board from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let irqprom_slice = rom_set.require_region("irqprom")?;
        let proms = rom_set.require_region("proms")?;

        let mut irqprom = [0u8; 0x100];
        let copy_irq = irqprom_slice.len().min(0x100);
        irqprom[..copy_irq].copy_from_slice(&irqprom_slice[..copy_irq]);

        let palette = build_palette(proms);
        let mut char_clut = [0u8; 0x80];
        let mut spr_clut = [0u8; 0x100];
        if proms.len() >= 0xA0 {
            char_clut.copy_from_slice(&proms[0x20..0xA0]);
        }
        if proms.len() >= 0x220 {
            spr_clut.copy_from_slice(&proms[0x120..0x220]);
        }

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            irqprom,
            palette,
            char_clut,
            spr_clut,
            chars: decode_chars(chars_rom),
            sprites: decode_sprites(sprites_rom),
            cpu: crate::z80::power_on(),
            work_ram: [0; 0x1000],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            spriteram: [0; 0x180],
            flip_screen: false,
            irq_pending: false,
            irq_vector: 0xD7,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            ay_clock_accum: 0,
            sample_frac: 0,
            audio_buf: Vec::with_capacity(1024),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
        };
        board.reset();
        Ok(board)
    }

    fn read_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        let encode_stick = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x08;
            }
            v
        };

        let mut sys = 0xFFu8;
        if p2.has(ArcadePad::BTN1) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::BTN1) {
            sys &= !0x08;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x40;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            sys &= !0x80;
        }

        // DSW1 default: Coin A 1C/1C (0x07), Coin B 1C/1C (0x38), 3 lives (0xC0) => 0xFF.
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xFF
        };
        if self.config.free_play {
            dsw1 &= !0x3F;
        }

        // DSW2 default: Upright (0x00), Bonus 10k/50k/50k+ (0x0E), Demo Sounds On (0x10),
        // Demo Music On (0x20), Flip Off (0x40), unused (0x80) => 0xFE.
        let dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xFE
        };

        (encode_stick(p1), encode_stick(p2), sys, dsw1, dsw2)
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.render_bg();
        self.render_sprites();
    }

    fn render_bg(&mut self) {
        let flip = self.flip_screen;
        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let eff_y = if flip { 255 - sy } else { sy };
            let tile_row = eff_y >> 3;
            let py_in_tile = eff_y & 7;

            for fb_x in 0..SCREEN_W as usize {
                let eff_x = if flip { 255 - fb_x } else { fb_x };
                let tile_col = eff_x >> 3;
                let px_in_tile = eff_x & 7;

                let idx = (tile_row << 5) | tile_col;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx]) | (usize::from(attr & 0x80) << 1);
                let color = usize::from(attr & 0x1F);
                let flip_x = (attr & 0x20) != 0;
                let flip_y = (attr & 0x40) != 0;

                let tx = if flip_x { 7 - px_in_tile } else { px_in_tile };
                let ty = if flip_y { 7 - py_in_tile } else { py_in_tile };
                let pen = self.chars.tile(code)[ty * 8 + tx];
                let entry = self.char_clut[color * 4 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 1);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip = self.flip_screen;
        for offs in (0..self.spriteram.len()).step_by(16).rev() {
            let code = usize::from(self.spriteram[offs] & 0x7F);
            let attr = self.spriteram[offs + 4];
            let color = usize::from(attr & 0x0F);
            let mut flip_x = (attr & 0x10) != 0;
            let mut flip_y = (attr & 0x20) != 0;
            let mut sy = i32::from(self.spriteram[offs + 8]);
            let mut sx = i32::from(self.spriteram[offs + 12]);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flip_x = !flip_x;
                flip_y = !flip_y;
            }

            let pixels = self.sprites.tile(code);
            let dst_y = sy - VIS_Y0;

            for x_base in [sx, sx - 256] {
                for ty in 0..16usize {
                    let py = dst_y + ty as i32;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let src_y = if flip_y { 15 - ty } else { ty };
                    let src_row = src_y * 16;
                    for tx in 0..16usize {
                        let px = x_base + tx as i32;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let src_x = if flip_x { 15 - tx } else { tx };
                        let pen = pixels[src_row + src_x];
                        if pen == 15 {
                            continue;
                        }
                        let entry = self.spr_clut[color * 16 + usize::from(pen)] & 0x0F;
                        let rgba = self.palette.get(16 + usize::from(entry));
                        self.fb.put_pixel_prio(px, py, rgba, 2);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for HigemaruBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Capcom Pirate Ship Higemaru ({}): Z80 @ 3 MHz, 2x AY-3-8910 @ 1.5 MHz, 256x224 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.flip_screen = false;
        self.irq_pending = false;
        self.irq_vector = 0xD7;
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.ay_clock_accum = 0;
        self.sample_frac = 0;
        self.audio_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, in_system, dsw1, dsw2) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        self.audio_buf.clear();

        let frame_cycles =
            scale_cycles(CYCLES_PER_LINE * TOTAL_SCANLINES as u64, self.config.cpu_speed_percent);
        let grid =
            LineGrid::new(self.cpu.cycles(), frame_cycles, TOTAL_SCANLINES as u32, VBLANK_LINE);

        for sl in 0..TOTAL_SCANLINES {
            let i = sl as u32;
            let irq = self.irqprom[grid.scanline(i) as usize & 0xFF];
            let live = grid.live(i);
            if live && (irq & 0x08) != 0 {
                self.irq_vector = 0xC7 | ((irq << 3) & 0x18);
                self.irq_pending = true;
            }

            let target = grid.line_end(i);
            {
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    spriteram: &mut self.spriteram,
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    ay1_addr: &mut self.ay1_addr,
                    ay2_addr: &mut self.ay2_addr,
                    flip_screen: &mut self.flip_screen,
                    irq_pending: &mut self.irq_pending,
                    irq_vector: self.irq_vector,
                    in_p1,
                    in_p2,
                    in_system,
                    dsw1,
                    dsw2,
                };
                self.cpu.run(&mut bus, target);
            }

            let line_samples =
                ((out_frames * (sl + 1)) / TOTAL_SCANLINES) - ((out_frames * sl) / TOTAL_SCANLINES);
            for _ in 0..line_samples {
                self.ay_clock_accum += AY_CLOCK_HZ;
                let clocks = (self.ay_clock_accum / u64::from(DEFAULT_SAMPLE_RATE)) as u32;
                self.ay_clock_accum %= u64::from(DEFAULT_SAMPLE_RATE);
                self.ay1.clock_many(clocks);
                self.ay2.clock_many(clocks);
                if render_audio {
                    let sum = ((self.ay1.output() + self.ay2.output()) * 8_000.0)
                        .clamp(-32_768.0, 32_767.0) as i16;
                    self.audio_buf.push(sum);
                }
            }
        }

        if render_audio && !self.audio_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.audio_buf, route(0.25, SSG_8000));
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_frame();
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"HIGE", 1, |io, _| {
            self.cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.spriteram.state(io);
            self.flip_screen.state(io);
            self.irq_pending.state(io);
            self.irq_vector.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.ay_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}
