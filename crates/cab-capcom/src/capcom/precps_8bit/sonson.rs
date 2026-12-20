//! Capcom Son Son (`sonson`, `sonsonj`, 1984) arcade board driver.
//!
//! Hardware overview (derived from audited MAME `mame0289` `src/mame/capcom/sonson.cpp`,
//! BSD-3-Clause, copyright Mirko Buffoni):
//! - Main CPU: Motorola MC6809 / HD68B09P @ 1.500 MHz E-clock (`12 MHz / 2 / 4`), VBlank IRQ.
//! - Sound CPU: Motorola MC6809 / HD68B09P @ 1.500 MHz E-clock (`12 MHz / 2 / 4`), periodic
//!   240 Hz IRQ + main-triggered FIRQ via LS259 latch (`$3019`), sound latch at `$3010`/`$A000`,
//!   and 2x AY-3-8910 @ 1.500 MHz (`$2000..=$2001`, `$4000..=$4001`).
//! - Video: 240x240 visible (`8..248, 8..248` of 256x256 @ 55.40 Hz), 32x32 8x8 BG tilemap
//!   with split horizontal scroll (rows `0..5` fixed, rows `5..32` scrolled by `$3000`),
//!   24 16x16 sprites (`$2020..=$207F`), 32-entry resistor-weighted RGB444 PROM palette +
//!   char & sprite CLUT PROMs.

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{SSG_8000, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_m6809::{Bus as Bus6809, Cpu as Cpu6809};
use forge_state::{StateIo, Stateful};
use forge_ym2149::Ym2149;

use super::common::{DecodedGfx, GfxLayout};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier registered in `cab-drivers`.
pub const DRIVER_ID: &str = "sonson";

const SCREEN_W: u32 = 240;
const SCREEN_H: u32 = 240;
const VIS_X0: i32 = 8;
const VIS_Y0: i32 = 8;
const REFRESH_HZ: f64 = 55.40;
const REFRESH_HZ_MILLI: u64 = 55_400;
const E_CLOCK_HZ: u64 = 1_500_000; // 12 MHz / 2 / 4
const CYCLES_PER_FRAME: u64 = 27_076; // round(1_500_000 / 55.40)
const AUDIO_IRQ_PERIOD_CYCLES: u64 = 6_250; // exact: 1_500_000 / 240 Hz
const AY_CLOCK_HZ: u64 = 1_500_000;
const SLICES_PER_FRAME: usize = 32;

/// Registry constructor for the Son Son arcade board driver.
///
/// # Errors
/// Returns an error if required ROM regions are missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(SonsonBoard::new(rom_set, config)?))
}

#[inline]
const fn resistor4(v: u8) -> u8 {
    let b0 = v & 1;
    let b1 = (v >> 1) & 1;
    let b2 = (v >> 2) & 1;
    let b3 = (v >> 3) & 1;
    0x0E * b0 + 0x1F * b1 + 0x43 * b2 + 0x8F * b3
}

fn build_palette(proms: &[u8]) -> Palette {
    let mut pal = Palette::new(32);
    for i in 0..32 {
        let gb = proms.get(i).copied().unwrap_or(0);
        let r_raw = proms.get(i + 0x20).copied().unwrap_or(0);
        let r = resistor4(r_raw);
        let g = resistor4(gb >> 4);
        let b = resistor4(gb);
        pal.set_rgb(i, r, g, b);
    }
    pal
}

fn decode_chars(rom: &[u8]) -> DecodedGfx {
    let half = (rom.len() / 2) * 8;
    let planes = [half, 0];
    const X_OFF: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    const Y_OFF: [usize; 8] = [0, 8, 16, 24, 32, 40, 48, 56];
    let layout = GfxLayout {
        width: 8,
        height: 8,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 8 * 8,
    };
    let total = (rom.len() / 2) / 8;
    DecodedGfx::decode_count(rom, &layout, total)
}

fn decode_sprites(rom: &[u8]) -> DecodedGfx {
    let third = (rom.len() / 3) * 8;
    let planes = [third * 2, third, 0];
    const X_OFF: [usize; 16] = [135, 134, 133, 132, 131, 130, 129, 128, 7, 6, 5, 4, 3, 2, 1, 0];
    const Y_OFF: [usize; 16] = [0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120];
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &planes,
        x_offsets: &X_OFF,
        y_offsets: &Y_OFF,
        char_increment: 32 * 8,
    };
    let total = (rom.len() / 3) / 32;
    DecodedGfx::decode_count(rom, &layout, total)
}

struct MainBus<'a> {
    rom: &'a [u8],
    work_ram: &'a mut [u8; 0x1000],
    videoram: &'a mut [u8; 0x400],
    colorram: &'a mut [u8; 0x400],
    spriteram: &'a mut [u8; 0x60],
    scroll_x: &'a mut u8,
    ls259: &'a mut u8,
    flip_screen: &'a mut bool,
    soundlatch: &'a mut u8,
    audio_firq_pending: &'a mut bool,
    irq_pending: &'a mut bool,
    in_p1: u8,
    in_p2: u8,
    in_system: u8,
    dsw1: u8,
    dsw2: u8,
}

impl Bus6809 for MainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFF8 || addr == 0xFFF9 {
            *self.irq_pending = false;
        }
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)],
            0x1000..=0x13FF => self.videoram[usize::from(addr - 0x1000)],
            0x1400..=0x17FF => self.colorram[usize::from(addr - 0x1400)],
            0x2020..=0x207F => self.spriteram[usize::from(addr - 0x2020)],
            0x3002 => self.in_p1,
            0x3003 => self.in_p2,
            0x3004 => self.in_system,
            0x3005 => self.dsw1,
            0x3006 => self.dsw2,
            0x4000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.work_ram[usize::from(addr)] = val,
            0x1000..=0x13FF => self.videoram[usize::from(addr - 0x1000)] = val,
            0x1400..=0x17FF => self.colorram[usize::from(addr - 0x1400)] = val,
            0x2020..=0x207F => self.spriteram[usize::from(addr - 0x2020)] = val,
            0x3000 => *self.scroll_x = val,
            0x3008 => {} // watchdog / unused Y scroll
            0x3010 => *self.soundlatch = val,
            0x3018..=0x301F => {
                let bit = (addr & 7) as u8;
                let mask = 1u8 << bit;
                let prev = (*self.ls259 & mask) != 0;
                let next = (val & 1) != 0;
                if next {
                    *self.ls259 |= mask;
                } else {
                    *self.ls259 &= !mask;
                }
                match bit {
                    0 => {
                        // Q0 inverted -> flip screen.
                        *self.flip_screen = !next;
                    }
                    1 => {
                        // Q1 rising edge (low -> high) triggers FIRQ on sound CPU.
                        if next && !prev {
                            *self.audio_firq_pending = true;
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }
}

struct SoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    soundlatch: u8,
    ay1: &'a mut Ym2149,
    ay2: &'a mut Ym2149,
    ay1_addr: &'a mut u8,
    ay2_addr: &'a mut u8,
    irq_pending: &'a mut bool,
    firq_pending: &'a mut bool,
}

impl Bus6809 for SoundBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        if addr == 0xFFF8 || addr == 0xFFF9 {
            *self.irq_pending = false;
        } else if addr == 0xFFF6 || addr == 0xFFF7 {
            *self.firq_pending = false;
        }
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)],
            0xA000 => self.soundlatch,
            0xE000..=0xFFFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x07FF => self.ram[usize::from(addr)] = val,
            0x2000 => *self.ay1_addr = val & 0x0F,
            0x2001 => self.ay1.write(*self.ay1_addr, val),
            0x4000 => *self.ay2_addr = val & 0x0F,
            0x4001 => self.ay2.write(*self.ay2_addr, val),
            _ => {}
        }
    }
}

/// Emulated Capcom Son Son arcade board.
pub struct SonsonBoard {
    desc: &'static RomSetDesc,
    config: DriverConfig,

    // Immutable ROM and decoded graphics data.
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    palette: Palette,
    char_clut: [u8; 0x100],
    spr_clut: [u8; 0x100],
    chars: DecodedGfx,
    sprites: DecodedGfx,

    // Main MC6809 state and memory.
    main_cpu: Cpu6809,
    work_ram: [u8; 0x1000],
    videoram: [u8; 0x400],
    colorram: [u8; 0x400],
    spriteram: [u8; 0x60],
    scroll_x: u8,
    ls259: u8,
    flip_screen: bool,
    main_irq_pending: bool,
    main_cycle_carry: u32,
    /// Main CPU cycles on the board's clock grid (`crate::frame`).
    main_clock: u64,

    // Audio MC6809 state and AY-3-8910 pair.
    audio_cpu: Cpu6809,
    audio_ram: [u8; 0x800],
    soundlatch: u8,
    ay1: Ym2149,
    ay2: Ym2149,
    ay1_addr: u8,
    ay2_addr: u8,
    audio_irq_pending: bool,
    audio_firq_pending: bool,
    audio_irq_accum: u64,
    audio_cycle_carry: u32,
    ay_clock_accum: u64,
    sample_frac: u64,
    audio_buf: Vec<i16>,
    mixer: AudioMixer,

    fb: Framebuffer,
}

impl SonsonBoard {
    /// Creates a new Son Son board from the loaded ROM set and configuration.
    ///
    /// # Errors
    /// Returns an error if any required ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let chars_rom = rom_set.require_region("chars")?;
        let sprites_rom = rom_set.require_region("sprites")?;
        let proms = rom_set.require_region("proms")?;

        let palette = build_palette(proms);
        let mut char_clut = [0u8; 0x100];
        let mut spr_clut = [0u8; 0x100];
        if proms.len() >= 0x140 {
            char_clut.copy_from_slice(&proms[0x040..0x140]);
        }
        if proms.len() >= 0x240 {
            spr_clut.copy_from_slice(&proms[0x140..0x240]);
        }

        let mut board = Self {
            desc: rom_set.desc,
            config: *config,
            main_rom,
            audio_rom,
            palette,
            char_clut,
            spr_clut,
            chars: decode_chars(chars_rom),
            sprites: decode_sprites(sprites_rom),
            main_cpu: Cpu6809::new(),
            work_ram: [0; 0x1000],
            videoram: [0; 0x400],
            colorram: [0; 0x400],
            spriteram: [0; 0x60],
            scroll_x: 0,
            ls259: 0x01,
            flip_screen: false,
            main_irq_pending: false,
            main_cycle_carry: 0,
            main_clock: 0,
            audio_cpu: Cpu6809::new(),
            audio_ram: [0; 0x800],
            soundlatch: 0,
            ay1: Ym2149::ay38910(),
            ay2: Ym2149::ay38910(),
            ay1_addr: 0,
            ay2_addr: 0,
            audio_irq_pending: false,
            audio_firq_pending: false,
            audio_irq_accum: 0,
            audio_cycle_carry: 0,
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

        let encode_pad = |pad: ArcadePad| -> u8 {
            let mut v = 0xFFu8;
            if pad.has(ArcadePad::BTN1) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::RIGHT) {
                v &= !0x08;
            }
            if pad.has(ArcadePad::UP) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::DOWN) {
                v &= !0x20;
            }
            v
        };

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::START) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            sys &= !0x02;
        }
        if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
            sys &= !0x10;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x20;
        }

        // DSW1 default: 1C/1C (0x0F), Coin A (0x10), Demo Sounds On (0x00), Service Off (0x40),
        // Flip Off (0x80) => 0xDF.
        let mut dsw1 = if input.dip_a != 0 {
            input.dip_a
        } else if self.config.dip_a != 0 {
            self.config.dip_a
        } else {
            0xDF
        };
        if self.config.free_play {
            dsw1 &= !0x0F;
        }
        if input.service_active || p1.has(ArcadePad::TEST) {
            dsw1 &= !0x40;
        }

        // DSW2 default: 3 lives (0x03), 2P 2 credits (0x00), Bonus 20k/80k/100k (0x08),
        // Normal difficulty (0x40), Freeze Off (0x80) => 0xCB.
        let mut dsw2 = if input.dip_b != 0 {
            input.dip_b
        } else if self.config.dip_b != 0 {
            self.config.dip_b
        } else {
            0xCB
        };
        match self.config.difficulty {
            Difficulty::Default => {}
            Difficulty::Easiest | Difficulty::Easy => dsw2 = (dsw2 & !0x60) | 0x60,
            Difficulty::Normal => dsw2 = (dsw2 & !0x60) | 0x40,
            Difficulty::Hard => dsw2 = (dsw2 & !0x60) | 0x20,
            Difficulty::Hardest => dsw2 &= !0x60,
        }

        (encode_pad(p1), encode_pad(p2), sys, dsw1, dsw2)
    }

    fn render_frame(&mut self) {
        self.fb.clear([0, 0, 0, 0xFF]);
        self.render_bg();
        self.render_sprites();
    }

    fn render_bg(&mut self) {
        let flip = self.flip_screen;
        let scroll_x = usize::from(self.scroll_x);

        for fb_y in 0..SCREEN_H as usize {
            let sy = fb_y + VIS_Y0 as usize;
            let eff_y = if flip { 255 - sy } else { sy };
            let tile_row = eff_y >> 3;
            let py_in_tile = eff_y & 7;
            let row_scroll = if tile_row >= 5 { scroll_x } else { 0 };

            for fb_x in 0..SCREEN_W as usize {
                let sx = fb_x + VIS_X0 as usize;
                let eff_x = if flip { 255 - sx } else { sx };
                let map_x = (eff_x + row_scroll) & 0xFF;
                let tile_col = map_x >> 3;
                let px_in_tile = map_x & 7;

                let idx = (tile_row << 5) | tile_col;
                let attr = self.colorram[idx];
                let code = usize::from(self.videoram[idx]) + 256 * usize::from(attr & 0x03);
                let color = usize::from((attr >> 2) & 0x3F);

                let pen = self.chars.tile(code)[py_in_tile * 8 + px_in_tile];
                let entry = self.char_clut[color * 4 + usize::from(pen)] & 0x0F;
                let rgba = self.palette.get(usize::from(entry));
                self.fb.put_pixel_prio(fb_x as i32, fb_y as i32, rgba, 1);
            }
        }
    }

    fn render_sprites(&mut self) {
        let flip = self.flip_screen;
        for offs in (0..self.spriteram.len()).step_by(4).rev() {
            let b0 = self.spriteram[offs];
            let b1 = self.spriteram[offs + 1];
            let b2 = self.spriteram[offs + 2];
            let b3 = self.spriteram[offs + 3];

            let code = usize::from(b2) + (usize::from(b1 & 0x20) << 3);
            let color = usize::from(b1 & 0x1F);
            let mut flip_x = (b1 & 0x40) == 0;
            let mut flip_y = (b1 & 0x80) == 0;
            let mut sx = i32::from(b3);
            let mut sy = i32::from(b0);

            if flip {
                sx = 240 - sx;
                sy = 240 - sy;
                flip_x = !flip_x;
                flip_y = !flip_y;
            }

            let pixels = self.sprites.tile(code);
            let positions = [(sx, sy), (sx - 256, sy), (sx, sy - 256)];
            for (px_base, py_base) in positions {
                let dst_x = px_base - VIS_X0;
                let dst_y = py_base - VIS_Y0;
                for ty in 0..16usize {
                    let py = dst_y + ty as i32;
                    if !(0..SCREEN_H as i32).contains(&py) {
                        continue;
                    }
                    let src_y = if flip_y { 15 - ty } else { ty };
                    let src_row = src_y * 16;
                    for tx in 0..16usize {
                        let px = dst_x + tx as i32;
                        if !(0..SCREEN_W as i32).contains(&px) {
                            continue;
                        }
                        let src_x = if flip_x { 15 - tx } else { tx };
                        let pen = pixels[src_row + src_x];
                        if pen == 0 {
                            continue;
                        }
                        let entry = self.spr_clut[color * 8 + usize::from(pen)] & 0x0F;
                        let rgba = self.palette.get(0x10 | usize::from(entry));
                        self.fb.put_pixel_prio(px, py, rgba, 2);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for SonsonBoard {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Capcom Son Son ({}): 2x MC6809 @ 1.5 MHz, 2x AY-3-8910 @ 1.5 MHz, 240x240 @ {:.2} Hz",
            self.desc.shortname, REFRESH_HZ
        )
    }

    fn reset(&mut self) {
        self.work_ram.fill(0);
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.spriteram.fill(0);
        self.scroll_x = 0;
        self.ls259 = 0x01;
        self.flip_screen = false;
        self.main_irq_pending = false;
        self.main_cycle_carry = 0;
        self.main_clock = 0;

        self.audio_ram.fill(0);
        self.soundlatch = 0;
        self.ay1 = Ym2149::ay38910();
        self.ay2 = Ym2149::ay38910();
        self.ay1_addr = 0;
        self.ay2_addr = 0;
        self.audio_irq_pending = false;
        self.audio_firq_pending = false;
        self.audio_irq_accum = 0;
        self.audio_cycle_carry = 0;
        self.ay_clock_accum = 0;
        self.sample_frac = 0;
        self.audio_buf.clear();
        self.mixer.reset();
        self.fb.clear([0, 0, 0, 0xFF]);

        {
            let mut bus = MainBus {
                rom: &self.main_rom,
                work_ram: &mut self.work_ram,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                spriteram: &mut self.spriteram,
                scroll_x: &mut self.scroll_x,
                ls259: &mut self.ls259,
                flip_screen: &mut self.flip_screen,
                soundlatch: &mut self.soundlatch,
                audio_firq_pending: &mut self.audio_firq_pending,
                irq_pending: &mut self.main_irq_pending,
                in_p1: 0xFF,
                in_p2: 0xFF,
                in_system: 0xFF,
                dsw1: 0xDF,
                dsw2: 0xCB,
            };
            self.main_cpu.reset(&mut bus);
            self.main_cpu.set_irq(false);
            self.main_cpu.set_firq(false);
            self.main_cpu.set_nmi(false);
        }

        {
            let mut bus = SoundBus {
                rom: &self.audio_rom,
                ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                ay1: &mut self.ay1,
                ay2: &mut self.ay2,
                ay1_addr: &mut self.ay1_addr,
                ay2_addr: &mut self.ay2_addr,
                irq_pending: &mut self.audio_irq_pending,
                firq_pending: &mut self.audio_firq_pending,
            };
            self.audio_cpu.reset(&mut bus);
            self.audio_cpu.set_irq(false);
            self.audio_cpu.set_firq(false);
            self.audio_cpu.set_nmi(false);
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (in_p1, in_p2, in_system, dsw1, dsw2) = self.read_ports(input);

        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / REFRESH_HZ_MILLI) as usize).max(1);
        self.sample_frac %= REFRESH_HZ_MILLI;

        self.mixer.begin_frame(out_frames);
        self.audio_buf.clear();

        // The frame starts at VBLANK (line 248 of 256 at 55.40 Hz) on the 1.5 MHz E clock; no
        // VBLANK interrupt at power on (`crate::frame`).
        let clock = 1_500_000 * u64::from(self.config.cpu_speed_percent.clamp(25, 400)) / 100;
        let (start, end) = crate::frame::bounds_rate(self.main_clock, clock, 5540, 100);
        let main_frame_cycles = (end as i64 - start) as u64;
        let audio_frame_cycles = CYCLES_PER_FRAME;
        let mut prev_audio = 0u64;

        for slice in 0..SLICES_PER_FRAME {
            if slice == 0 && start >= 0 {
                self.main_irq_pending = true;
            }

            let target_main = crate::frame::at(
                start,
                main_frame_cycles * (slice as u64 + 1) / SLICES_PER_FRAME as u64,
            );
            let main_budget = (target_main - self.main_clock) as u32;
            self.main_clock = target_main;

            let mut spent = self.main_cycle_carry;
            while spent < main_budget {
                self.main_cpu.set_irq(self.main_irq_pending);
                let mut bus = MainBus {
                    rom: &self.main_rom,
                    work_ram: &mut self.work_ram,
                    videoram: &mut self.videoram,
                    colorram: &mut self.colorram,
                    spriteram: &mut self.spriteram,
                    scroll_x: &mut self.scroll_x,
                    ls259: &mut self.ls259,
                    flip_screen: &mut self.flip_screen,
                    soundlatch: &mut self.soundlatch,
                    audio_firq_pending: &mut self.audio_firq_pending,
                    irq_pending: &mut self.main_irq_pending,
                    in_p1,
                    in_p2,
                    in_system,
                    dsw1,
                    dsw2,
                };
                spent = spent.saturating_add(self.main_cpu.step(&mut bus));
                self.main_cpu.set_irq(self.main_irq_pending);
            }
            self.main_cycle_carry = spent.saturating_sub(main_budget);

            let target_audio =
                (audio_frame_cycles * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = (target_audio - prev_audio) as u32;
            prev_audio = target_audio;

            let mut a_spent = self.audio_cycle_carry;
            while a_spent < audio_budget {
                self.audio_cpu.set_irq(self.audio_irq_pending);
                self.audio_cpu.set_firq(self.audio_firq_pending);
                let mut bus = SoundBus {
                    rom: &self.audio_rom,
                    ram: &mut self.audio_ram,
                    soundlatch: self.soundlatch,
                    ay1: &mut self.ay1,
                    ay2: &mut self.ay2,
                    ay1_addr: &mut self.ay1_addr,
                    ay2_addr: &mut self.ay2_addr,
                    irq_pending: &mut self.audio_irq_pending,
                    firq_pending: &mut self.audio_firq_pending,
                };
                let cyc = self.audio_cpu.step(&mut bus);
                self.audio_cpu.set_irq(self.audio_irq_pending);
                self.audio_cpu.set_firq(self.audio_firq_pending);
                a_spent = a_spent.saturating_add(cyc);

                self.audio_irq_accum += u64::from(cyc);
                if self.audio_irq_accum >= AUDIO_IRQ_PERIOD_CYCLES {
                    self.audio_irq_accum %= AUDIO_IRQ_PERIOD_CYCLES;
                    self.audio_irq_pending = true;
                }
            }
            self.audio_cycle_carry = a_spent.saturating_sub(audio_budget);

            let slice_samples = ((out_frames * (slice + 1)) / SLICES_PER_FRAME)
                - ((out_frames * slice) / SLICES_PER_FRAME);
            for _ in 0..slice_samples {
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

        // Keep E_CLOCK_HZ referenced for documentation clarity.
        let _ = E_CLOCK_HZ;

        if render_audio && !self.audio_buf.is_empty() {
            self.mixer.mix_resampled_mono(&self.audio_buf, route(0.30, SSG_8000));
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
        io.section(*b"SONS", 2, |io, ver| {
            self.main_cpu.state(io);
            self.work_ram.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.spriteram.state(io);
            self.scroll_x.state(io);
            self.ls259.state(io);
            self.flip_screen.state(io);
            self.main_irq_pending.state(io);
            self.main_cycle_carry.state(io);

            self.audio_cpu.state(io);
            self.audio_ram.state(io);
            self.soundlatch.state(io);
            self.ay1.state(io);
            self.ay2.state(io);
            self.ay1_addr.state(io);
            self.ay2_addr.state(io);
            self.audio_irq_pending.state(io);
            self.audio_firq_pending.state(io);
            self.audio_irq_accum.state(io);
            self.audio_cycle_carry.state(io);
            self.ay_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
            if ver >= 2 {
                self.main_clock.state(io);
            }
        });
    }
}
