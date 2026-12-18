//! Capcom Hyper Dyne Side Arms & Philko variants (Turtle Ship, Dyger, Twin Falcons, Whizz) driver.
//!
//! Hardware architecture (derived from audited MAME `mame0289` BSD-3-Clause
//! `src/mame/capcom/sidearms.cpp` and `sidearms_v.cpp`, copyright Paul Leaman & Curt Coder):
//! - Main CPU: Zilog Z80 at 8.000 MHz (`16 MHz / 2`), 32 KiB fixed ROM + banked 16 KiB ROM,
//!   2 interrupts per frame at scanlines 112 and 240.
//! - Sound CPU:
//!   - Side Arms / Turtle Ship / Dyger: Z80 at 4.000 MHz + dual YM2203 at 4.000 MHz (YM1 Timer IRQ).
//!   - Twin Falcons / Whizz: Z80 at 4.000 MHz + Yamaha YM2151 (OPM) at 4.000 MHz, soundlatch IRQ.
//! - Video: 384x224 visible (`x = 64..448, y = 16..240` of 512x256, 61.0352 Hz):
//!   - Hardware EPROM-driven starfield layer (Side Arms only, `user1` ROM).
//!   - 32x32 4bpp ROM-based scrolling background tilemap (`128x128` in `gfx4` with address bit swap).
//!   - 16x16 4bpp buffered sprites (0x1000 bytes, 32-byte stride, region priority ordering on Side Arms / Turtle Ship).
//!   - 8x8 2bpp foreground character layer (`64x32` row-major, pen 3 transparent).
//!   - 1024-entry split xBRG444 palette RAM (`palette` low byte `RRRR_GGGG`, `palette_ext` high byte `xxxx_BBBB`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_state::{StateIo, Stateful};
use forge_ym2151::{CLOCKS_PER_SAMPLE as OPM_CLOCKS_PER_SAMPLE, Ym2151};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, LineGrid, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig,
    pal4bit, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver family identifier for Capcom Side Arms & Philko board hardware.
pub const DRIVER_ID: &str = "sidearms";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 224;
const VIS_X0: i32 = 64;
const VIS_Y0: i32 = 16;
const TOTAL_LINES: u32 = 256;
const VBLANK_LINE: u32 = 240;
const SOUND_CLOCK_HZ: u64 = 4_000_000;
const YM_CLOCK_HZ: u64 = 4_000_000;
const REFRESH_HZ: f64 = 8_000_000.0 / (512.0 * 256.0);
const MAIN_CYCLES_PER_FRAME: u64 = 131_072; // 8_000_000 / 61.03515625

const CHAR_PLANES: [usize; 2] = [4, 0];
const CHAR_X: [usize; 8] = [0, 1, 2, 3, 8, 9, 10, 11];
const CHAR_Y: [usize; 8] = [0, 16, 32, 48, 64, 80, 96, 112];

const SPRITE_X: [usize; 16] = [0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267];
const SPRITE_Y: [usize; 16] =
    [0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240];

const TILE_X: [usize; 32] = [
    0, 1, 2, 3, 8, 9, 10, 11, 512, 513, 514, 515, 520, 521, 522, 523, 1024, 1025, 1026, 1027, 1032,
    1033, 1034, 1035, 1536, 1537, 1538, 1539, 1544, 1545, 1546, 1547,
];
const TILE_Y: [usize; 32] = [
    0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240, 256, 272, 288, 304,
    320, 336, 352, 368, 384, 400, 416, 432, 448, 464, 480, 496,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidearmsVariant {
    Sidearms,
    Turtship,
    Dyger,
    Whizz,
}

fn flip_fb_180(fb: &mut Framebuffer) {
    let rgba = fb.rgba_mut();
    let total_px = rgba.len() / 4;
    for i in 0..(total_px / 2) {
        let j = total_px - 1 - i;
        let a = i * 4;
        let b = j * 4;
        for c in 0..4 {
            rgba.swap(a + c, b + c);
        }
    }
}

/// YM2151 (OPM) Z80 sound board used by Twin Falcons and Whizz.
struct WhizzSoundBoard {
    rom: Vec<u8>,
    cpu: Z80Cpu,
    ram: [u8; 0x800],
    ym: Ym2151,
    soundlatch: u8,
    irq_pending: bool,
    ym_clock_accum: u64,
    sample_frac: u64,
    stereo_buf: Vec<i16>,
    mixer: AudioMixer,
}

struct WhizzSoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    ym: &'a mut Ym2151,
    soundlatch: &'a mut u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for WhizzSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xF800..=0xFFFF => self.ram[usize::from(addr - 0xF800)],
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        if (0xF800..=0xFFFF).contains(&addr) {
            self.ram[usize::from(addr - 0xF800)] = val;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        match port & 0xFF {
            0x00..=0x01 => self.ym.read_port((port & 1) as u8),
            0xC0 => {
                *self.irq_pending = false;
                *self.soundlatch
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        match port & 0xFF {
            0x00..=0x01 => self.ym.write_port((port & 1) as u8, value),
            0x40 => {}
            _ => {}
        }
        0
    }

    fn int(&mut self, _at: u64) -> bool {
        *self.irq_pending
    }
}

impl WhizzSoundBoard {
    fn new(rom: Vec<u8>) -> Self {
        Self {
            rom,
            cpu: crate::z80::power_on(),
            ram: [0; 0x800],
            ym: Ym2151::new(),
            soundlatch: 0,
            irq_pending: false,
            ym_clock_accum: 0,
            sample_frac: 0,
            stereo_buf: Vec::with_capacity(2048),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        }
    }

    fn reset(&mut self) {
        self.cpu.reset();
        self.ram.fill(0);
        self.ym.reset();
        self.soundlatch = 0;
        self.irq_pending = false;
        self.ym_clock_accum = 0;
        self.sample_frac = 0;
        self.stereo_buf.clear();
        self.mixer.reset();
    }

    fn pulse_reset(&mut self) {
        self.cpu.reset();
        self.ym.reset();
        self.irq_pending = false;
    }

    fn write_latch(&mut self, val: u8) {
        self.soundlatch = val;
        self.irq_pending = true;
    }

    fn step_frame(&mut self, render_audio: bool) -> &[i16] {
        let hz_milli = (REFRESH_HZ * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / hz_milli) as usize).max(1);
        self.sample_frac %= hz_milli;

        self.mixer.begin_frame(out_frames);
        self.stereo_buf.clear();

        let total_cpu_cycles = ((SOUND_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
        let slices = 32u64;
        let mut prev_cpu = 0u64;
        let ym_clocks_per_step = u64::from(OPM_CLOCKS_PER_SAMPLE) * SOUND_CLOCK_HZ;

        for slice in 0..slices {
            let target_rel = total_cpu_cycles * (slice + 1) / slices;
            let delta = target_rel - prev_cpu;
            prev_cpu = target_rel;

            let target_abs = self.cpu.cycles().saturating_add(delta);
            let mut bus = WhizzSoundBus {
                rom: &self.rom,
                ram: &mut self.ram,
                ym: &mut self.ym,
                soundlatch: &mut self.soundlatch,
                irq_pending: &mut self.irq_pending,
            };
            self.cpu.run(&mut bus, target_abs);

            self.ym_clock_accum += delta * YM_CLOCK_HZ;
            while self.ym_clock_accum >= ym_clocks_per_step {
                self.ym_clock_accum -= ym_clocks_per_step;
                if render_audio {
                    let (l, r) = self.ym.step_sample();
                    self.stereo_buf.push(l);
                    self.stereo_buf.push(r);
                } else {
                    self.ym.step_timers_only(1);
                }
            }
        }

        if render_audio && !self.stereo_buf.is_empty() {
            // Both YM2151 outputs to the mono speaker at 1.0 (MAME `sidearms.cpp` `whizz`); the
            // gain is set against MAME's measured level (`forge-ym2151`'s output scale).
            self.mixer.mix_resampled_stereo(&self.stereo_buf, 2048);
        }
        self.mixer.finish_frame(false)
    }

    fn samples(&self) -> &[i16] {
        self.mixer.samples()
    }
}

impl Stateful for WhizzSoundBoard {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"WHZS", 1, |io, _| {
            self.cpu.state(io);
            self.ram.state(io);
            self.ym.state(io);
            self.soundlatch.state(io);
            self.irq_pending.state(io);
            self.ym_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
        });
    }
}

enum SidearmsSound {
    Opn(Box<OpnSoundBoard>),
    Whizz(Box<WhizzSoundBoard>),
}

impl SidearmsSound {
    fn reset(&mut self) {
        match self {
            Self::Opn(s) => s.reset(),
            Self::Whizz(s) => s.reset(),
        }
    }

    fn pulse_reset(&mut self) {
        match self {
            Self::Opn(s) => {
                s.set_reset(true);
                s.set_reset(false);
            }
            Self::Whizz(s) => s.pulse_reset(),
        }
    }

    fn write_latch(&mut self, val: u8) {
        match self {
            Self::Opn(s) => s.write_latch(val),
            Self::Whizz(s) => s.write_latch(val),
        }
    }

    fn step_frame(&mut self, render_audio: bool) {
        match self {
            Self::Opn(s) => {
                let _ = s.step_frame(render_audio);
            }
            Self::Whizz(s) => {
                let _ = s.step_frame(render_audio);
            }
        }
    }

    fn samples(&self) -> &[i16] {
        match self {
            Self::Opn(s) => s.samples(),
            Self::Whizz(s) => s.samples(),
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        match self {
            Self::Opn(s) => s.state(io),
            Self::Whizz(s) => s.state(io),
        }
    }
}

struct SidearmsBus<'a> {
    variant: SidearmsVariant,
    rom: &'a [u8],
    bank: &'a mut u8,
    palram: &'a mut [u8; 0x400],
    palram_ext: &'a mut [u8; 0x400],
    palette: &'a mut Palette,
    videoram: &'a mut [u8; 0x800],
    colorram: &'a mut [u8; 0x800],
    work_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x1000],
    sprite_buf: &'a mut [u8; 0x1000],
    bg_scrollx: &'a mut [u8; 2],
    bg_scrolly: &'a mut [u8; 2],
    bgon: &'a mut bool,
    objon: &'a mut bool,
    staron: &'a mut bool,
    charon: &'a mut bool,
    flipon: &'a mut bool,
    hflop_74a_n: &'a mut u32,
    hcount_191: &'a mut u32,
    vcount_191: &'a mut u32,
    sound: &'a mut SidearmsSound,
    ports: [u8; 8],
    irq_pending: &'a mut bool,
}

impl SidearmsBus<'_> {
    fn update_palette(&mut self, idx: usize) {
        let rg = self.palram[idx];
        let b = self.palram_ext[idx];
        self.palette.set_rgb(idx, pal4bit(rg >> 4), pal4bit(rg), pal4bit(b));
    }

    fn control_w(&mut self, data: u8) {
        if (data & 0x10) != 0 {
            self.sound.pulse_reset();
        }
        let new_staron = (data & 0x20) != 0;
        if *self.staron != new_staron {
            *self.staron = new_staron;
            *self.hflop_74a_n = 1;
            *self.hcount_191 = 0;
            *self.vcount_191 = 0;
        }
        *self.charon = (data & 0x40) != 0;
        *self.flipon = (data & 0x80) != 0;
    }

    fn star_scrollx_w(&mut self) {
        let last = *self.hcount_191;
        *self.hcount_191 = (*self.hcount_191 + 1) & 0x1FF;
        if (*self.hcount_191 & !last & 0x100) != 0 {
            *self.hflop_74a_n ^= 1;
        }
    }

    fn star_scrolly_w(&mut self) {
        *self.vcount_191 = (*self.vcount_191 + 1) & 0xFF;
    }

    fn turtship_ports_r(&self, offset: usize) -> u8 {
        let mut res = 0u8;
        for (i, &port) in self.ports.iter().enumerate().take(5) {
            res |= ((port >> offset) & 1) << i;
        }
        res
    }
}

impl Z80Bus for SidearmsBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = 0x8000 + usize::from(*self.bank) * 0x4000 + usize::from(addr - 0x8000);
                self.rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => match self.variant {
                SidearmsVariant::Sidearms => match addr {
                    0xC800..=0xC805 => self.ports[usize::from(addr - 0xC800)],
                    0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)],
                    0xD800..=0xDFFF => self.colorram[usize::from(addr - 0xD800)],
                    0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
                    0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)],
                    _ => 0xFF,
                },
                SidearmsVariant::Turtship | SidearmsVariant::Dyger => match addr {
                    0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)],
                    0xD000..=0xDFFF => self.spriteram[usize::from(addr - 0xD000)],
                    0xE800..=0xE807 => self.turtship_ports_r(usize::from(addr - 0xE800)),
                    0xF000..=0xF7FF => self.videoram[usize::from(addr - 0xF000)],
                    0xF800..=0xFFFF => self.colorram[usize::from(addr - 0xF800)],
                    _ => 0xFF,
                },
                SidearmsVariant::Whizz => match addr {
                    0xC800..=0xC807 => self.ports[usize::from(addr - 0xC800)],
                    0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)],
                    0xD800..=0xDFFF => self.colorram[usize::from(addr - 0xD800)],
                    0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)],
                    0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)],
                    _ => 0xFF,
                },
            },
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match self.variant {
            SidearmsVariant::Sidearms => match addr {
                0xC000..=0xC3FF => {
                    let idx = usize::from(addr - 0xC000);
                    self.palram[idx] = val;
                    self.update_palette(idx);
                }
                0xC400..=0xC7FF => {
                    let idx = usize::from(addr - 0xC400);
                    self.palram_ext[idx] = val;
                    self.update_palette(idx);
                }
                0xC800 => self.sound.write_latch(val),
                0xC801 => *self.bank = val & 0x07,
                0xC802 => self.sprite_buf.copy_from_slice(self.spriteram),
                0xC804 => self.control_w(val),
                0xC805 => self.star_scrollx_w(),
                0xC806 => self.star_scrolly_w(),
                0xC808..=0xC809 => self.bg_scrollx[usize::from(addr - 0xC808)] = val,
                0xC80A..=0xC80B => self.bg_scrolly[usize::from(addr - 0xC80A)] = val,
                0xC80C => {
                    *self.bgon = (val & 0x01) != 0;
                    *self.objon = (val & 0x02) != 0;
                }
                0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.colorram[usize::from(addr - 0xD800)] = val,
                0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
                0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)] = val,
                _ => {}
            },
            SidearmsVariant::Turtship | SidearmsVariant::Dyger => match addr {
                0xC000..=0xCFFF => self.work_ram[usize::from(addr - 0xC000)] = val,
                0xD000..=0xDFFF => self.spriteram[usize::from(addr - 0xD000)] = val,
                0xE000..=0xE3FF => {
                    let idx = usize::from(addr - 0xE000);
                    self.palram[idx] = val;
                    self.update_palette(idx);
                }
                0xE400..=0xE7FF => {
                    let idx = usize::from(addr - 0xE400);
                    self.palram_ext[idx] = val;
                    self.update_palette(idx);
                }
                0xE800 => self.sound.write_latch(val),
                0xE801 => *self.bank = val & 0x07,
                0xE802 => self.sprite_buf.copy_from_slice(self.spriteram),
                0xE804 => self.control_w(val),
                0xE805 => self.star_scrollx_w(),
                0xE806 => self.star_scrolly_w(),
                0xE808..=0xE809 => self.bg_scrollx[usize::from(addr - 0xE808)] = val,
                0xE80A..=0xE80B => self.bg_scrolly[usize::from(addr - 0xE80A)] = val,
                0xE80C => {
                    *self.bgon = (val & 0x01) != 0;
                    *self.objon = (val & 0x02) != 0;
                }
                0xF000..=0xF7FF => self.videoram[usize::from(addr - 0xF000)] = val,
                0xF800..=0xFFFF => self.colorram[usize::from(addr - 0xF800)] = val,
                _ => {}
            },
            SidearmsVariant::Whizz => match addr {
                0xC000..=0xC3FF => {
                    let idx = usize::from(addr - 0xC000);
                    self.palram[idx] = val;
                    self.update_palette(idx);
                }
                0xC400..=0xC7FF => {
                    let idx = usize::from(addr - 0xC400);
                    self.palram_ext[idx] = val;
                    self.update_palette(idx);
                }
                0xC800 => self.sound.write_latch(val),
                0xC801 => {
                    // bitswap<2>(data, 6, 7): bit 6 -> bit 1, bit 7 -> bit 0.
                    *self.bank = ((val >> 5) & 0x02) | ((val >> 7) & 0x01);
                }
                0xC802 => self.sprite_buf.copy_from_slice(self.spriteram),
                0xC804 => self.control_w(val),
                0xC808..=0xC809 => self.bg_scrollx[usize::from(addr - 0xC808)] = val,
                0xC80A..=0xC80B => self.bg_scrolly[usize::from(addr - 0xC80A)] = val,
                0xC80C => {
                    *self.bgon = (val & 0x01) != 0;
                    *self.objon = (val & 0x02) != 0;
                }
                0xD000..=0xD7FF => self.videoram[usize::from(addr - 0xD000)] = val,
                0xD800..=0xDFFF => self.colorram[usize::from(addr - 0xD800)] = val,
                0xE805 => {
                    self.work_ram[usize::from(addr - 0xE000)] = val;
                    self.star_scrollx_w();
                }
                0xE806 => {
                    self.work_ram[usize::from(addr - 0xE000)] = val;
                    self.star_scrolly_w();
                }
                0xE000..=0xEFFF => self.work_ram[usize::from(addr - 0xE000)] = val,
                0xF000..=0xFFFF => self.spriteram[usize::from(addr - 0xF000)] = val,
                _ => {}
            },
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

/// Emulated Capcom Side Arms & Philko derivative arcade board.
pub struct SidearmsDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    variant: SidearmsVariant,
    main_rom: Vec<u8>,
    tilerom: Vec<u8>,
    star_rom: Vec<u8>,
    chars: DecodedGfx,
    tiles: DecodedGfx,
    sprites: DecodedGfx,
    main_cpu: Z80Cpu,
    bank: u8,
    palram: [u8; 0x400],
    palram_ext: [u8; 0x400],
    palette: Palette,
    videoram: [u8; 0x800],
    colorram: [u8; 0x800],
    work_ram: [u8; 0x1000],
    spriteram: [u8; 0x1000],
    sprite_buf: [u8; 0x1000],
    bg_scrollx: [u8; 2],
    bg_scrolly: [u8; 2],
    bgon: bool,
    objon: bool,
    staron: bool,
    charon: bool,
    flipon: bool,
    hflop_74a_n: u32,
    hcount_191: u32,
    vcount_191: u32,
    latch_374: u32,
    irq_pending: bool,
    sound: SidearmsSound,
    fb: Framebuffer,
}

impl SidearmsDriver {
    fn rebuild_palette(&mut self) {
        for idx in 0..1024usize {
            let rg = self.palram[idx];
            let b = self.palram_ext[idx];
            self.palette.set_rgb(idx, pal4bit(rg >> 4), pal4bit(rg), pal4bit(b));
        }
    }

    fn build_ports(&self, input: &FrameInput, in_vblank: bool) -> [u8; 8] {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut ports = [0xFFu8; 8];

        match self.variant {
            SidearmsVariant::Sidearms => {
                let mut system = 0xF7u8; // bit 3 is active-HIGH VBLANK
                if p1.has(ArcadePad::START) {
                    system &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    system &= !0x02;
                }
                if in_vblank {
                    system |= 0x08;
                }
                if p1.has(ArcadePad::COIN) || p1.has(ArcadePad::SERVICE) {
                    system &= !0x40;
                }
                if p2.has(ArcadePad::COIN) {
                    system &= !0x80;
                }

                let mut in_p1 = 0xFFu8;
                if p1.has(ArcadePad::RIGHT) {
                    in_p1 &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in_p1 &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    in_p1 &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    in_p1 &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in_p1 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    in_p1 &= !0x20;
                }
                if p1.has(ArcadePad::BTN3) {
                    in_p1 &= !0x40;
                }

                let mut in_p2 = 0xFFu8;
                if p2.has(ArcadePad::RIGHT) {
                    in_p2 &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    in_p2 &= !0x02;
                }
                if p2.has(ArcadePad::DOWN) {
                    in_p2 &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    in_p2 &= !0x08;
                }
                if p2.has(ArcadePad::BTN1) {
                    in_p2 &= !0x10;
                }
                if p2.has(ArcadePad::BTN2) {
                    in_p2 &= !0x20;
                }
                if p2.has(ArcadePad::BTN3) {
                    in_p2 &= !0x40;
                }

                let mut dsw0 = if input.dip_a != 0 {
                    input.dip_a
                } else if self.config.dip_a != 0 {
                    self.config.dip_a
                } else {
                    let diff = match self.config.difficulty {
                        Difficulty::Easiest => 0x07,
                        Difficulty::Easy => 0x05,
                        Difficulty::Hard => 0x02,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default | Difficulty::Normal => 0x04,
                    };
                    0xF8 | diff
                };
                if input.service_active || p1.has(ArcadePad::TEST) {
                    dsw0 &= !0x80;
                }

                let dsw1 = if input.dip_b != 0 {
                    input.dip_b
                } else if self.config.dip_b != 0 {
                    self.config.dip_b
                } else {
                    0xFF
                };

                ports[0] = system;
                ports[1] = in_p1;
                ports[2] = in_p2;
                ports[3] = dsw0;
                ports[4] = dsw1;
                ports[5] = 0xFF; // DSW2 (Freeze off)
            }
            SidearmsVariant::Turtship | SidearmsVariant::Dyger => {
                let mut system = 0xF7u8;
                if p1.has(ArcadePad::START) {
                    system &= !0x01;
                }
                if self.variant == SidearmsVariant::Turtship && p2.has(ArcadePad::START) {
                    system &= !0x02;
                }
                if in_vblank {
                    system |= 0x08;
                }
                if self.variant == SidearmsVariant::Turtship && p1.has(ArcadePad::SERVICE) {
                    system &= !0x20;
                }
                if p1.has(ArcadePad::COIN) {
                    system &= !0x40;
                }
                if self.variant == SidearmsVariant::Turtship && p2.has(ArcadePad::COIN) {
                    system &= !0x80;
                }

                let mut in_p1 = 0xFFu8;
                if p1.has(ArcadePad::RIGHT) {
                    in_p1 &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in_p1 &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    in_p1 &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    in_p1 &= !0x08;
                }
                if p1.has(ArcadePad::BTN1) {
                    in_p1 &= !0x10;
                }
                if p1.has(ArcadePad::BTN2) {
                    in_p1 &= !0x20;
                }
                if p1.has(ArcadePad::BTN3) {
                    in_p1 &= !0x40;
                }

                let mut in_p2 = 0xFFu8;
                if self.variant == SidearmsVariant::Turtship {
                    if p2.has(ArcadePad::RIGHT) {
                        in_p2 &= !0x01;
                    }
                    if p2.has(ArcadePad::LEFT) {
                        in_p2 &= !0x02;
                    }
                    if p2.has(ArcadePad::DOWN) {
                        in_p2 &= !0x04;
                    }
                    if p2.has(ArcadePad::UP) {
                        in_p2 &= !0x08;
                    }
                    if p2.has(ArcadePad::BTN1) {
                        in_p2 &= !0x10;
                    }
                    if p2.has(ArcadePad::BTN2) {
                        in_p2 &= !0x20;
                    }
                    if p2.has(ArcadePad::BTN3) {
                        in_p2 &= !0x40;
                    }
                }

                let dsw0 = if input.dip_a != 0 {
                    input.dip_a
                } else if self.config.dip_a != 0 {
                    self.config.dip_a
                } else {
                    let diff = match self.config.difficulty {
                        Difficulty::Hard | Difficulty::Hardest => 0x00,
                        _ => 0x10,
                    };
                    0xAD | diff
                };

                let mut dsw1 = if input.dip_b != 0 {
                    input.dip_b
                } else if self.config.dip_b != 0 {
                    self.config.dip_b
                } else if self.variant == SidearmsVariant::Turtship {
                    0xEB
                } else {
                    0xF7
                };
                if input.service_active || p1.has(ArcadePad::TEST) {
                    dsw1 &= !0x01;
                }

                ports[0] = system;
                ports[1] = in_p1;
                ports[2] = in_p2;
                ports[3] = dsw0;
                ports[4] = dsw1;
            }
            SidearmsVariant::Whizz => {
                let dsw0 = if input.dip_a != 0 {
                    input.dip_a
                } else if self.config.dip_a != 0 {
                    self.config.dip_a
                } else {
                    let diff = match self.config.difficulty {
                        Difficulty::Easiest => 0x07,
                        Difficulty::Easy => 0x05,
                        Difficulty::Hard => 0x02,
                        Difficulty::Hardest => 0x00,
                        Difficulty::Default | Difficulty::Normal => 0x04,
                    };
                    0xF8 | diff
                };
                let dsw1 = if input.dip_b != 0 {
                    input.dip_b
                } else if self.config.dip_b != 0 {
                    self.config.dip_b
                } else {
                    0xFF
                };
                let dsw2 = 0xFFu8;

                let mut in0 = 0xFFu8;
                if p1.has(ArcadePad::START) {
                    in0 &= !0x01;
                }
                if p2.has(ArcadePad::START) {
                    in0 &= !0x02;
                }
                if p1.has(ArcadePad::COIN) {
                    in0 &= !0x04;
                }
                if p2.has(ArcadePad::COIN) {
                    in0 &= !0x08;
                }

                let mut in1 = 0xFFu8;
                if p1.has(ArcadePad::RIGHT) {
                    in1 &= !0x01;
                }
                if p1.has(ArcadePad::LEFT) {
                    in1 &= !0x02;
                }
                if p1.has(ArcadePad::DOWN) {
                    in1 &= !0x04;
                }
                if p1.has(ArcadePad::UP) {
                    in1 &= !0x08;
                }
                if p1.has(ArcadePad::SERVICE) {
                    in1 &= !0x10;
                }

                let mut in2 = 0xFFu8;
                if p2.has(ArcadePad::RIGHT) {
                    in2 &= !0x01;
                }
                if p2.has(ArcadePad::LEFT) {
                    in2 &= !0x02;
                }
                if p2.has(ArcadePad::DOWN) {
                    in2 &= !0x04;
                }
                if p2.has(ArcadePad::UP) {
                    in2 &= !0x08;
                }

                let mut in3 = 0xEFu8; // bit 4 is active-HIGH VBLANK
                if p1.has(ArcadePad::BTN1) {
                    in3 &= !0x01;
                }
                if p1.has(ArcadePad::BTN2) {
                    in3 &= !0x02;
                }
                if in_vblank {
                    in3 |= 0x10;
                }

                let mut in4 = 0xFFu8;
                if p2.has(ArcadePad::BTN1) {
                    in4 &= !0x01;
                }
                if p2.has(ArcadePad::BTN2) {
                    in4 &= !0x02;
                }

                ports[0] = dsw0;
                ports[1] = dsw1;
                ports[2] = dsw2;
                ports[3] = in0;
                ports[4] = in1;
                ports[5] = in2;
                ports[6] = in3;
                ports[7] = in4;
            }
        }
        ports
    }

    fn draw_starfield(&mut self) {
        self.fb.clear(self.palette.get(0));
        if self.variant != SidearmsVariant::Sidearms || !self.staron || self.star_rom.len() < 0x4000
        {
            return;
        }

        let hflop = self.hflop_74a_n;
        let vcount = self.vcount_191;
        let hcount = self.hcount_191 & 0xFF;

        for y in 16..240u32 {
            let mut hadd = (hcount + 64) & !0x1F;
            let vadd_init = vcount.wrapping_add(y);
            let mut idx =
                ((vadd_init << 4) & 0xFF0) | ((hflop ^ (hadd >> 8)) << 3) | ((hadd >> 5) & 7);
            self.latch_374 = u32::from(self.star_rom[(idx as usize) + 0x3000]);

            hadd = hcount + 63;

            for x in 64..448u32 {
                let prev = hadd;
                hadd = hcount + (x & 0xFF);
                let vadd = vcount.wrapping_add(y);

                if ((vadd ^ (x >> 3)) & 4) == 0 {
                    continue;
                }
                if ((vadd | (hadd >> 1)) & 2) != 0 {
                    continue;
                }
                if (!prev & 0x1F) == 0 {
                    idx = ((vadd << 4) & 0xFF0) | ((hflop ^ (hadd >> 8)) << 3) | ((hadd >> 5) & 7);
                    self.latch_374 = u32::from(self.star_rom[(idx as usize) + 0x3000]);
                }
                if (!((self.latch_374 ^ hadd) ^ 1) & 0x1F) != 0 {
                    continue;
                }
                let pal_idx = ((self.latch_374 >> 5) | 0x378) as usize;
                self.fb.put_pixel_prio(
                    (x as i32) - VIS_X0,
                    (y as i32) - VIS_Y0,
                    self.palette.get(pal_idx),
                    0,
                );
            }
        }
    }

    fn draw_sprites_region(&mut self, start_offset: usize, end_offset: usize) {
        let mut offs = end_offset as i32 - 32;
        while offs >= start_offset as i32 {
            let o = offs as usize;
            let y = self.sprite_buf[o + 2];
            if y != 0 && self.sprite_buf[o + 5] != 0xC3 {
                let attr = self.sprite_buf[o + 1];
                let color = usize::from(attr & 0x0F);
                let code = usize::from(self.sprite_buf[o]) + ((usize::from(attr) << 3) & 0x700);
                let x = i32::from(self.sprite_buf[o + 3]) + ((i32::from(attr) << 4) & 0x100);

                let pixels = self.sprites.tile(code);
                self.fb.blit_indexed(
                    x - VIS_X0,
                    i32::from(y) - VIS_Y0,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    512 + color * 16,
                    Some(15),
                    false,
                    false,
                    2,
                );
            }
            offs -= 32;
        }
    }

    fn render_frame(&mut self) {
        // 1. Starfield (clears screen to palette[0] first).
        self.draw_starfield();

        // 2. ROM-based 32x32 scrolling background tilemap (128x128 = 4096x4096).
        if self.bgon && self.tilerom.len() >= 0x8000 {
            let scroll_x =
                i32::from(self.bg_scrollx[0]) | (i32::from(self.bg_scrollx[1] & 0x0F) << 8);
            let scroll_y =
                i32::from(self.bg_scrolly[0]) | (i32::from(self.bg_scrolly[1] & 0x0F) << 8);
            let is_sidearms = self.variant == SidearmsVariant::Sidearms;

            for vis_y in 0..SCREEN_H as i32 {
                let map_y = (vis_y + VIS_Y0 + scroll_y).rem_euclid(4096);
                let tile_row = (map_y >> 5) as usize;
                let py_in_tile = (map_y & 31) as usize;
                for vis_x in 0..SCREEN_W as i32 {
                    let map_x = (vis_x + VIS_X0 + scroll_x).rem_euclid(4096);
                    let tile_col = (map_x >> 5) as usize;
                    let px_in_tile = (map_x & 31) as usize;

                    let offset = ((tile_row << 7) + tile_col) << 1;
                    let addr =
                        ((offset & 0xF801) | ((offset & 0x0700) >> 7) | ((offset & 0x00FE) << 3))
                            & 0x7FFF;
                    let lo = self.tilerom[addr];
                    let attr = self.tilerom[addr + 1];

                    let (code, color) = if is_sidearms {
                        let c = usize::from(lo) | ((usize::from(attr) << 8) & 0x100);
                        let col = usize::from((attr >> 3) & 0x1F);
                        (c, col)
                    } else {
                        let hi = ((usize::from(attr) >> 6) & 0x02) | (usize::from(attr) & 0x01);
                        let c = usize::from(lo) | (hi << 8);
                        let col = usize::from((attr >> 3) & 0x0F);
                        (c, col)
                    };
                    let flip_x = (attr & 0x02) != 0;
                    let flip_y = (attr & 0x04) != 0;

                    let sx = if flip_x { 31 - px_in_tile } else { px_in_tile };
                    let sy = if flip_y { 31 - py_in_tile } else { py_in_tile };
                    let pen = self.tiles.tile(code)[sy * 32 + sx];
                    if is_sidearms && pen == 15 {
                        continue;
                    }
                    self.fb.put_pixel_prio(
                        vis_x,
                        vis_y,
                        self.palette.get(color * 16 + usize::from(pen)),
                        1,
                    );
                }
            }
        }

        // 3. Sprites.
        if self.objon {
            if matches!(self.variant, SidearmsVariant::Dyger | SidearmsVariant::Whizz) {
                self.draw_sprites_region(0x0000, 0x1000);
            } else {
                self.draw_sprites_region(0x0700, 0x0800);
                self.draw_sprites_region(0x0E00, 0x1000);
                self.draw_sprites_region(0x0800, 0x0F00);
                self.draw_sprites_region(0x0000, 0x0700);
            }
        }

        // 4. Foreground 8x8 characters (64x32 row-major, visible cols 8..56, rows 2..30).
        if self.charon {
            for row in 2..30usize {
                let dst_y = (row as i32) * 8 - VIS_Y0;
                for col in 8..56usize {
                    let dst_x = (col as i32) * 8 - VIS_X0;
                    let idx = row * 64 + col;
                    let attr = self.colorram[idx];
                    let code = usize::from(self.videoram[idx]) + ((usize::from(attr) << 2) & 0x300);
                    let color = usize::from(attr & 0x3F);
                    let pixels = self.chars.tile(code);
                    self.fb.blit_indexed(
                        dst_x,
                        dst_y,
                        8,
                        8,
                        pixels,
                        &self.palette,
                        768 + color * 4,
                        Some(3),
                        false,
                        false,
                        3,
                    );
                }
            }
        }

        if self.flipon {
            flip_fb_180(&mut self.fb);
        }
    }
}

impl ArcadeDriver for SidearmsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            SidearmsVariant::Whizz => {
                "Philko Twin Falcons / Whizz (Z80 8 MHz + Z80 4 MHz + YM2151)".to_string()
            }
            SidearmsVariant::Turtship | SidearmsVariant::Dyger => {
                "Philko Side Arms Hardware (Z80 8 MHz + Z80 4 MHz + 2x YM2203)".to_string()
            }
            SidearmsVariant::Sidearms => {
                "Capcom Side Arms (Z80 8 MHz + Z80 4 MHz + 2x YM2203)".to_string()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let total_cycles = scale_cycles(MAIN_CYCLES_PER_FRAME, self.config.cpu_speed_percent);
        let grid = LineGrid::new(self.main_cpu.cycles(), total_cycles, TOTAL_LINES, VBLANK_LINE);
        // Frame lines from VBLANK (240): VBlank to line 16, IRQs at lines 240 and 112.
        let spans: [(u32, u32, bool, bool); 4] = [
            (0, 16, true, true),
            (16, 32, true, false),
            (32, 128, false, false),
            (128, 256, false, true),
        ];

        for (start_l, end_l, in_vblank, fire_irq) in spans {
            if fire_irq && grid.live(start_l) {
                self.irq_pending = true;
            }
            let ports = self.build_ports(input, in_vblank);
            let target_abs = grid.line_end(end_l - 1);
            let mut bus = SidearmsBus {
                variant: self.variant,
                rom: &self.main_rom,
                bank: &mut self.bank,
                palram: &mut self.palram,
                palram_ext: &mut self.palram_ext,
                palette: &mut self.palette,
                videoram: &mut self.videoram,
                colorram: &mut self.colorram,
                work_ram: &mut self.work_ram,
                spriteram: &mut self.spriteram,
                sprite_buf: &mut self.sprite_buf,
                bg_scrollx: &mut self.bg_scrollx,
                bg_scrolly: &mut self.bg_scrolly,
                bgon: &mut self.bgon,
                objon: &mut self.objon,
                staron: &mut self.staron,
                charon: &mut self.charon,
                flipon: &mut self.flipon,
                hflop_74a_n: &mut self.hflop_74a_n,
                hcount_191: &mut self.hcount_191,
                vcount_191: &mut self.vcount_191,
                sound: &mut self.sound,
                ports,
                irq_pending: &mut self.irq_pending,
            };
            self.main_cpu.run(&mut bus, target_abs);
        }

        self.sound.step_frame(render_audio);

        if render_video {
            self.render_frame();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.bank = 0;
        self.palram.fill(0);
        self.palram_ext.fill(0);
        self.rebuild_palette();
        self.videoram.fill(0);
        self.colorram.fill(0);
        self.work_ram.fill(0);
        self.spriteram.fill(0);
        self.sprite_buf.fill(0);
        self.bg_scrollx = [0; 2];
        self.bg_scrolly = [0; 2];
        self.bgon = false;
        self.objon = false;
        self.staron = false;
        self.charon = false;
        self.flipon = false;
        self.hflop_74a_n = 1;
        self.hcount_191 = 0;
        self.vcount_191 = 0;
        self.latch_374 = 0;
        self.irq_pending = false;
        self.sound.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W, height: SCREEN_H, rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.sound.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"SARM", 1, |io, _| {
            self.main_cpu.state(io);
            self.bank.state(io);
            self.palram.state(io);
            self.palram_ext.state(io);
            self.videoram.state(io);
            self.colorram.state(io);
            self.work_ram.state(io);
            self.spriteram.state(io);
            self.sprite_buf.state(io);
            self.bg_scrollx.state(io);
            self.bg_scrolly.state(io);
            self.bgon.state(io);
            self.objon.state(io);
            self.staron.state(io);
            self.charon.state(io);
            self.flipon.state(io);
            self.hflop_74a_n.state(io);
            self.hcount_191.state(io);
            self.vcount_191.state(io);
            self.latch_374.state(io);
            self.irq_pending.state(io);
            self.sound.state(io);
            if io.loading() {
                self.rebuild_palette();
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Capcom Side Arms / Philko arcade board driver from a loaded ROM set.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let shortname = rom_set.desc.shortname;
    let variant = match shortname {
        "turtship" | "turtshipj" | "turtshipk" | "turtshipko" | "turtshipkn" => {
            SidearmsVariant::Turtship
        }
        "dyger" | "dygera" => SidearmsVariant::Dyger,
        "twinfalc" | "whizz" => SidearmsVariant::Whizz,
        _ => SidearmsVariant::Sidearms,
    };

    let main_rom = rom_set
        .region("maincpu")
        .ok_or_else(|| "sidearms: missing maincpu region".to_string())?
        .to_vec();
    let audio_rom = rom_set
        .region("audiocpu")
        .ok_or_else(|| "sidearms: missing audiocpu region".to_string())?
        .to_vec();
    let gfx1_raw =
        rom_set.region("gfx1").ok_or_else(|| "sidearms: missing gfx1 region".to_string())?;
    let gfx2_rom =
        rom_set.region("gfx2").ok_or_else(|| "sidearms: missing gfx2 region".to_string())?;
    let gfx3_rom =
        rom_set.region("gfx3").ok_or_else(|| "sidearms: missing gfx3 region".to_string())?;
    let tilerom =
        rom_set.region("gfx4").ok_or_else(|| "sidearms: missing gfx4 region".to_string())?.to_vec();
    let star_rom = rom_set.region("user1").map(|s| s.to_vec()).unwrap_or_default();

    // Unpack gfx1 per ROM layout quirks matching roms_opn.rs.
    let gfx1_unpacked: Vec<u8> = match shortname {
        "turtship" | "turtshipj" | "turtshipko" | "turtshipkn" | "dyger" | "dygera"
            if gfx1_raw.len() >= 0x8000 =>
        {
            gfx1_raw[0x4000..0x8000].to_vec()
        }
        "twinfalc" | "whizz" if gfx1_raw.len() >= 0x8000 => {
            let mut swapped = vec![0u8; 0x8000];
            swapped[0x0000..0x4000].copy_from_slice(&gfx1_raw[0x4000..0x8000]);
            swapped[0x4000..0x8000].copy_from_slice(&gfx1_raw[0x0000..0x4000]);
            swapped
        }
        _ => gfx1_raw.to_vec(),
    };

    let chars = DecodedGfx::decode_count(
        &gfx1_unpacked,
        &GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &CHAR_PLANES,
            x_offsets: &CHAR_X,
            y_offsets: &CHAR_Y,
            char_increment: 16 * 8,
        },
        gfx1_unpacked.len() / 16,
    );

    let tile_half_bits = (gfx2_rom.len() / 2) * 8;
    let tile_planes = [tile_half_bits + 4, tile_half_bits, 4, 0];
    let tiles = DecodedGfx::decode_count(
        gfx2_rom,
        &GfxLayout {
            width: 32,
            height: 32,
            plane_offsets: &tile_planes,
            x_offsets: &TILE_X,
            y_offsets: &TILE_Y,
            char_increment: 256 * 8,
        },
        (gfx2_rom.len() / 2) / 256,
    );

    let spr_half_bits = (gfx3_rom.len() / 2) * 8;
    let spr_planes = [spr_half_bits + 4, spr_half_bits, 4, 0];
    let sprites = DecodedGfx::decode_count(
        gfx3_rom,
        &GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &spr_planes,
            x_offsets: &SPRITE_X,
            y_offsets: &SPRITE_Y,
            char_increment: 64 * 8,
        },
        (gfx3_rom.len() / 2) / 64,
    );

    let sound = if variant == SidearmsVariant::Whizz {
        SidearmsSound::Whizz(Box::new(WhizzSoundBoard::new(audio_rom)))
    } else {
        SidearmsSound::Opn(Box::new(OpnSoundBoard::new(
            audio_rom,
            OpnSoundConfig {
                cpu_clock_hz: SOUND_CLOCK_HZ,
                ym_clock_hz: YM_CLOCK_HZ,
                refresh_hz: REFRESH_HZ,
                map_kind: OpnMapKind::Sidearms,
                irq_mode: OpnIrqMode::Ym1Timer,
                ym_readable: true,
                avengers_ack: false,
                gain_q8: 256,
            },
        )))
    };

    let mut driver = SidearmsDriver {
        desc: rom_set.desc,
        config: *config,
        variant,
        main_rom,
        tilerom,
        star_rom,
        chars,
        tiles,
        sprites,
        main_cpu: crate::z80::power_on(),
        bank: 0,
        palram: [0; 0x400],
        palram_ext: [0; 0x400],
        palette: Palette::new(1024),
        videoram: [0; 0x800],
        colorram: [0; 0x800],
        work_ram: [0; 0x1000],
        spriteram: [0; 0x1000],
        sprite_buf: [0; 0x1000],
        bg_scrollx: [0; 2],
        bg_scrolly: [0; 2],
        bgon: false,
        objon: false,
        staron: false,
        charon: false,
        flipon: false,
        hflop_74a_n: 1,
        hcount_191: 0,
        vcount_191: 0,
        latch_374: 0,
        irq_pending: false,
        sound,
        fb: Framebuffer::new(SCREEN_W, SCREEN_H),
    };
    driver.reset();
    Ok(Box::new(driver))
}
