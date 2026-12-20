//! Jaleco D-Day hardware driver (`ddayjlc`, `ddayjlca`).
//!
//! Hardware architecture derived from audited MAME `mame0289` `src/mame/jaleco/dday.cpp`
//! (BSD-3-Clause; Pierpaolo Prazzoli, Tomasz Slanina, Angelo Salese):
//! - Main CPU: Z80 at 3 MHz (`12 MHz / 4`), with Intel 8257 DMA controller and banked terrain ROM
//! - Audio CPU: Z80 at 3 MHz (`12 MHz / 4`)
//! - Audio: 2x AY-3-8910 at 1.5 MHz (`12 MHz / 8`), sound latch wired to AY1 Port A
//! - Video: 256x224 (`ROT90`, 60 Hz), 8x8 scrolling background tilemap (2 priority categories),
//!   8x8 foreground tilemap with opaque HUD borders, 16x16 sprites, 512-entry PROM palette.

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
pub const DRIVER_ID: &str = "ddayjlc";

const CPU_CLOCK_HZ: u64 = 3_000_000;
const AY_CLOCK_HZ: u64 = 1_500_000;
const REFRESH_HZ: f64 = 60.0;
const VIS_W: u32 = 256;
const VIS_H: u32 = 224;
const VIS_MIN_Y: i32 = 16;
const SLICES_PER_FRAME: usize = 16;
const FRAME_CYCLES: u64 = CPU_CLOCK_HZ / 60; // 50_000 cycles/frame

/// M54828P protection lookup table (from audited `dday.cpp`).
const PROT_DATA: [u8; 16] = [
    0x02, 0x02, 0x02, 0x02, 0x02, 0x00, 0x02, 0x00, 0x02, 0x02, 0x02, 0x00, 0x03, 0x01, 0x00, 0x03,
];

/// Intel 8257 4-channel DMA controller state (public Intel 8257 specification).
#[derive(Clone, Debug, Default)]
struct Dma8257 {
    addr: [u16; 4],
    count: [u16; 4],
    mode: u8,
    status: u8,
    msb: bool,
    latch: u8,
}

impl Dma8257 {
    fn reset(&mut self) {
        self.addr = [0; 4];
        self.count = [0; 4];
        self.mode = 0;
        self.status = 0;
        self.msb = false;
        self.latch = 0;
    }

    fn read(&mut self, reg: u8) -> u8 {
        match reg {
            0..=7 => {
                let ch = usize::from(reg >> 1);
                let val = if (reg & 1) == 0 { self.addr[ch] } else { self.count[ch] };
                let out = if self.msb { (val >> 8) as u8 } else { (val & 0xFF) as u8 };
                self.msb = !self.msb;
                out
            }
            8 => {
                let s = self.status;
                self.status &= 0xF0;
                s
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, reg: u8, val: u8) {
        match reg {
            0..=7 => {
                let ch = usize::from(reg >> 1);
                let target = if (reg & 1) == 0 { &mut self.addr[ch] } else { &mut self.count[ch] };
                if self.msb {
                    *target = (*target & 0x00FF) | (u16::from(val) << 8);
                } else {
                    *target = (*target & 0xFF00) | u16::from(val);
                }
                // Autoload: writing ch2 updates ch3 shadow if bit 7 of mode is set.
                if (self.mode & 0x80) != 0 && ch == 2 {
                    if (reg & 1) == 0 {
                        self.addr[3] = self.addr[2];
                    } else {
                        self.count[3] = self.count[2];
                    }
                }
                self.msb = !self.msb;
            }
            8 => {
                self.mode = val;
            }
            _ => {}
        }
    }
}

impl Stateful for Dma8257 {
    fn state(&mut self, io: &mut StateIo) {
        self.addr.state(io);
        self.count.state(io);
        self.mode.state(io);
        self.status.state(io);
        self.msb.state(io);
        self.latch.state(io);
    }
}

/// D-Day (Jaleco) arcade board state.
pub struct DdayJlcDriver {
    desc: &'static RomSetDesc,
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    terrain_rom: Vec<u8>,
    fg_color_prom: [u8; 0x100],
    palette_rgb: [[u8; 4]; 0x200],
    spr_gfx: DecodedGfx,
    fg_gfx: DecodedGfx,
    bg_gfx: DecodedGfx,

    main_cpu: Z80Cpu,
    audio_cpu: Z80Cpu,
    main_ram: [u8; 0x1000],
    spriteram: [u8; 0x400],
    videoram: [u8; 0x400],
    bgvram: [u8; 0x800],
    audio_ram: [u8; 0x400],

    dma: Dma8257,
    soundlatch: u8,
    char_bank: u8,
    bg_scroll_x: u8,
    bgadr: u8,
    rom_bank: usize,
    flip_screen: bool,
    main_nmi_enable: bool,
    sound_nmi_enable: bool,
    sound_irq_clock: bool,
    sound_irq_pending: bool,
    prot_addr: u8,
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

/// Constructs a [`DdayJlcDriver`] from a loaded ROM set and configuration.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let mut main_rom = rom_set.require_region("maincpu")?.to_vec();
    if main_rom.len() < 0x8000 {
        main_rom.resize(0x8000, 0xFF);
    }
    let mut audio_rom = rom_set.require_region("audiocpu")?.to_vec();
    if audio_rom.len() < 0x2000 {
        audio_rom.resize(0x2000, 0xFF);
    }
    let mut terrain_rom = rom_set.require_region("terrain")?.to_vec();
    if terrain_rom.len() < 0xC000 {
        terrain_rom.resize(0xC000, 0xFF);
    }

    // Unscramble gfx1 (sprites) per init_dday().
    let raw_gfx1 = rom_set.require_region("gfx1")?;
    let mut gfx1_rom = vec![0u8; raw_gfx1.len()];
    for (oldaddr, &byte) in raw_gfx1.iter().enumerate() {
        let newaddr = (oldaddr & 0x4007) | ((oldaddr >> 10) & 0x08) | ((oldaddr << 1) & 0x3FF0);
        if newaddr < gfx1_rom.len() {
            gfx1_rom[newaddr] = byte;
        }
    }

    let spr_half_bits = (gfx1_rom.len() / 2) * 8;
    let spr_layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &[0, spr_half_bits],
        x_offsets: &[64, 65, 66, 67, 68, 69, 70, 71, 0, 1, 2, 3, 4, 5, 6, 7],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 128, 136, 144, 152, 160, 168, 176, 184],
        char_increment: 16 * 16,
    };
    let spr_count = (gfx1_rom.len() / 2) / 32;
    let spr_gfx = DecodedGfx::decode_count(&gfx1_rom, &spr_layout, spr_count);

    let decode_8x8x2 = |rom: &[u8]| -> DecodedGfx {
        let half_bits = (rom.len() / 2) * 8;
        let layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[half_bits, 0],
            x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
            char_increment: 64,
        };
        DecodedGfx::decode_count(rom, &layout, (rom.len() / 2) / 8)
    };
    let fg_gfx = decode_8x8x2(rom_set.require_region("gfx2")?);
    let bg_gfx = decode_8x8x2(rom_set.require_region("gfx3")?);

    // Decode 512-color PROM palette + 256-byte foreground color map.
    let proms = rom_set.require_region("proms")?;
    let mut palette_rgb = [[0, 0, 0, 0xFF]; 0x200];
    for (i, slot) in palette_rgb.iter_mut().enumerate() {
        let lo = proms.get(i).copied().unwrap_or(0) & 0x0F;
        let hi = proms.get(i + 0x200).copied().unwrap_or(0) & 0x0F;
        let val = lo | (hi << 4);
        let r = 0x21 * (val & 1) + 0x47 * ((val >> 1) & 1) + 0x97 * ((val >> 2) & 1);
        let g = 0x21 * ((val >> 3) & 1) + 0x47 * ((val >> 4) & 1) + 0x97 * ((val >> 5) & 1);
        let b = 0x47 * ((val >> 6) & 1) + 0x97 * ((val >> 7) & 1);
        *slot = [r, g, b, 0xFF];
    }
    let mut fg_color_prom = [0u8; 0x100];
    if proms.len() >= 0x500 {
        fg_color_prom.copy_from_slice(&proms[0x400..0x500]);
    }

    let mut drv = DdayJlcDriver {
        desc: rom_set.desc,
        main_rom,
        audio_rom,
        terrain_rom,
        fg_color_prom,
        palette_rgb,
        spr_gfx,
        fg_gfx,
        bg_gfx,
        main_cpu: crate::z80::power_on(),
        audio_cpu: crate::z80::power_on(),
        main_ram: [0; 0x1000],
        spriteram: [0; 0x400],
        videoram: [0; 0x400],
        bgvram: [0; 0x800],
        audio_ram: [0; 0x400],
        dma: Dma8257::default(),
        soundlatch: 0,
        char_bank: 0,
        bg_scroll_x: 0,
        bgadr: 0,
        rom_bank: 0,
        flip_screen: false,
        main_nmi_enable: false,
        sound_nmi_enable: false,
        sound_irq_clock: false,
        sound_irq_pending: false,
        prot_addr: 0,
        free_play: config.free_play,
        cpu_speed_percent: config.cpu_speed_percent,
        main_cycle_carry: 0,
        audio_cycle_carry: 0,
        audio_frac: 0,
        ay1: AyRunner::ay38910(AY_CLOCK_HZ),
        ay2: AyRunner::ay38910(AY_CLOCK_HZ),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fb: Framebuffer::new(VIS_W, VIS_H),
    };
    drv.reset();
    Ok(Box::new(drv))
}

struct MainBus<'a> {
    main_rom: &'a [u8],
    terrain_rom: &'a [u8],
    main_ram: &'a mut [u8; 0x1000],
    spriteram: &'a mut [u8; 0x400],
    videoram: &'a mut [u8; 0x400],
    bgvram: &'a mut [u8; 0x800],
    dma: &'a mut Dma8257,
    soundlatch: &'a mut u8,
    char_bank: &'a mut u8,
    bg_scroll_x: &'a mut u8,
    bgadr: &'a mut u8,
    rom_bank: &'a mut usize,
    flip_screen: &'a mut bool,
    main_nmi_enable: &'a mut bool,
    sound_irq_clock: &'a mut bool,
    sound_irq_pending: &'a mut bool,
    prot_addr: &'a mut u8,
    p1: u8,
    p2: u8,
    sys: u8,
    dsw1: u8,
    dsw2: u8,
}

impl MainBus<'_> {
    fn mem_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x8FFF => self.main_ram[usize::from(addr - 0x8000)],
            0x9000..=0x93FF => self.spriteram[usize::from(addr - 0x9000)],
            0x9400..=0x97FF => self.videoram[usize::from(addr - 0x9400)],
            0x9800..=0x9FFF => self.bgvram[usize::from(addr - 0x9800)],
            0xA000..=0xDFFF => {
                let off = (*self.rom_bank) * 0x4000 + usize::from(addr - 0xA000);
                self.terrain_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }

    fn mem_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x8FFF => self.main_ram[usize::from(addr - 0x8000)] = val,
            0x9000..=0x93FF => self.spriteram[usize::from(addr - 0x9000)] = val,
            0x9400..=0x97FF => self.videoram[usize::from(addr - 0x9400)] = val,
            0x9800..=0x9FFF => {
                let off = usize::from(addr - 0x9800);
                if off == 0 {
                    *self.bg_scroll_x = val;
                }
                self.bgvram[off] = val;
            }
            _ => {}
        }
    }

    fn run_dma_transfer(&mut self) {
        // Channel 0 (MEM->IO latch) and Channel 1 (IO latch->MEM) copy burst.
        if (self.dma.mode & 0x03) != 0x03 {
            return;
        }
        let len0 = usize::from(self.dma.count[0] & 0x3FFF) + 1;
        let len1 = usize::from(self.dma.count[1] & 0x3FFF) + 1;
        let steps = len0.min(len1);
        for _ in 0..steps {
            let src_addr = self.dma.addr[0];
            let dst_addr = self.dma.addr[1];
            let byte = self.mem_read(src_addr);
            self.dma.latch = byte;
            self.mem_write(dst_addr, byte);
            self.dma.addr[0] = self.dma.addr[0].wrapping_add(1);
            self.dma.addr[1] = self.dma.addr[1].wrapping_add(1);
        }
        let rem0 = len0 - steps;
        let rem1 = len1 - steps;
        self.dma.count[0] = (self.dma.count[0] & 0xC000) | (rem0.saturating_sub(1) as u16 & 0x3FFF);
        self.dma.count[1] = (self.dma.count[1] & 0xC000) | (rem1.saturating_sub(1) as u16 & 0x3FFF);
        if rem0 == 0 {
            self.dma.status |= 0x01;
            if (self.dma.mode & 0x40) != 0 {
                self.dma.mode &= !0x01;
            }
        }
        if rem1 == 0 {
            self.dma.status |= 0x02;
            if (self.dma.mode & 0x40) != 0 {
                self.dma.mode &= !0x02;
            }
        }
    }
}

impl Z80Bus for MainBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xDFFF => self.mem_read(addr),
            0xE000..=0xE008 => self.dma.read((addr - 0xE000) as u8),
            0xF000 => self.p1,
            0xF080 => self.p2,
            0xF100 => {
                let prot = (PROT_DATA[usize::from(*self.prot_addr & 0x0F)] & 0x03) << 5;
                (self.sys & 0x9F) | prot
            }
            0xF180 => self.dsw1,
            0xF200 => self.dsw2,
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x9FFF => self.mem_write(addr, val),
            0xA000..=0xDFFF => {}
            0xE000..=0xE008 => self.dma.write((addr - 0xE000) as u8, val),
            0xF000 => *self.soundlatch = val,
            0xF080 => *self.char_bank = val & 1,
            0xF081 => *self.flip_screen = (val & 1) != 0,
            0xF083 => {
                if (val & 1) != 0 {
                    self.run_dma_transfer();
                }
            }
            0xF084 => *self.bgadr = (*self.bgadr & 0xFE) | (val & 1),
            0xF085 => *self.bgadr = (*self.bgadr & 0xFD) | ((val & 1) << 1),
            0xF086 => {
                *self.bgadr = (*self.bgadr & 0xFB) | ((val & 1) << 2);
                if *self.bgadr > 2 {
                    *self.bgadr = 0;
                }
                *self.rom_bank = usize::from(*self.bgadr);
            }
            0xF100 => {
                let bit0 = (val & 1) != 0;
                if !bit0 && *self.sound_irq_clock {
                    *self.sound_irq_pending = true;
                }
                *self.sound_irq_clock = bit0;
            }
            0xF101 => *self.main_nmi_enable = (val & 1) != 0,
            0xF102..=0xF105 => {
                let bit = (addr - 0xF102) as u8;
                *self.prot_addr = (*self.prot_addr & !(1 << bit)) | ((val & 1) << bit);
            }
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
        false
    }
}

struct AudioBus<'a> {
    audio_rom: &'a [u8],
    audio_ram: &'a mut [u8; 0x400],
    soundlatch: u8,
    sound_nmi_enable: &'a mut bool,
    irq_pending: &'a mut bool,
    ay1: &'a mut AyRunner,
    ay2: &'a mut AyRunner,
}

impl Z80Bus for AudioBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.audio_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x2000..=0x23FF => self.audio_ram[usize::from(addr - 0x2000)],
            0x3000 => {
                if self.ay1.addr == 14 {
                    self.soundlatch
                } else {
                    self.ay1.read_data()
                }
            }
            0x5000 => self.ay2.read_data(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x2000..=0x23FF => self.audio_ram[usize::from(addr - 0x2000)] = val,
            0x3000 => self.ay1.write_data(val),
            0x4000 => self.ay1.write_addr(val),
            0x5000 => self.ay2.write_data(val),
            0x6000 => self.ay2.write_addr(val),
            0x7000 => *self.sound_nmi_enable = (val & 1) != 0,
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

impl DdayJlcDriver {
    fn build_ports(&self, input: &FrameInput) -> (u8, u8, u8, u8, u8) {
        let map_p = |idx: usize| -> u8 {
            let bits = read_pad_with_stick(input, idx);
            let mut v = 0u8;
            if (bits & ArcadePad::UP) != 0 {
                v |= 0x01;
            }
            if (bits & ArcadePad::DOWN) != 0 {
                v |= 0x02;
            }
            if (bits & ArcadePad::RIGHT) != 0 {
                v |= 0x04;
            }
            if (bits & ArcadePad::LEFT) != 0 {
                v |= 0x08;
            }
            if (bits & ArcadePad::BTN1) != 0 {
                v |= 0x10;
            }
            if (bits & ArcadePad::BTN2) != 0 {
                v |= 0x20;
            }
            v
        };
        let p1 = map_p(0);
        let p2 = map_p(1);
        let mut sys = 0u8;
        if input.pads[0].has(ArcadePad::START) {
            sys |= 0x01;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys |= 0x02;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            sys |= 0x04;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            sys |= 0x08;
        }
        if input.service_active || input.pads[0].has(ArcadePad::SERVICE) {
            sys |= 0x10;
        }
        // DSW1: 3 lives (0x00), 1C/1C (0x00) or Free Play (0x1C), Upright (0x80).
        let mut dsw1 = if input.dip_a != 0 { input.dip_a } else { 0x80 };
        if self.free_play {
            dsw1 |= 0x1C;
        }
        let dsw2 = input.dip_b;
        (p1, p2, sys, dsw1, dsw2)
    }

    fn draw_bg(&mut self, category: u8, opaque: bool) {
        let scroll_x = i32::from(self.bg_scroll_x);
        let flip = self.flip_screen;
        for vy in 0..(VIS_H as i32) {
            let sy = VIS_MIN_Y + vy;
            let raw_y = if flip { 255 - sy } else { sy };
            let tile_y = ((raw_y >> 3) & 31) as usize;
            let py = (raw_y & 7) as usize;
            for vx in 0..(VIS_W as i32) {
                let raw_x = if flip { 255 - vx } else { vx };
                let map_x = (raw_x + scroll_x) & 0xFF;
                let tile_x = ((map_x >> 3) & 31) as usize;
                let px = (map_x & 7) as usize;
                let idx = tile_y * 32 + tile_x;
                let attr = self.bgvram[idx + 0x400];
                if (attr >> 7) != category {
                    continue;
                }
                let code = usize::from(self.bgvram[idx]) + (usize::from(attr & 0x08) << 5);
                let color = usize::from((attr & 0x07) | ((attr & 0x40) >> 3));
                let pixel = self.bg_gfx.pixel(code, px, py);
                if !opaque && pixel == 0 {
                    continue;
                }
                let pal = 0x100 + color * 4 + usize::from(pixel);
                put_pixel(&mut self.fb, vx as u32, vy as u32, self.palette_rgb[pal & 0x1FF]);
            }
        }
    }

    fn draw_fg(&mut self, x_min: i32, x_max: i32, opaque: bool) {
        let flip = self.flip_screen;
        for vy in 0..(VIS_H as i32) {
            let sy = VIS_MIN_Y + vy;
            let raw_y = if flip { 255 - sy } else { sy };
            let tile_y = ((raw_y >> 3) & 31) as usize;
            let py = (raw_y & 7) as usize;
            for vx in x_min..=x_max {
                if !(0..VIS_W as i32).contains(&vx) {
                    continue;
                }
                let raw_x = if flip { 255 - vx } else { vx };
                let tile_x = ((raw_x >> 3) & 31) as usize;
                let px = (raw_x & 7) as usize;
                let idx = tile_y * 32 + tile_x;
                let code = usize::from(self.videoram[idx]) + (usize::from(self.char_bank) << 8);
                let prom_idx = ((idx >> 2) & 0xE0) | (idx & 0x1F);
                let color = usize::from(self.fg_color_prom[prom_idx]);
                let pixel = self.fg_gfx.pixel(code, px, py);
                if !opaque && pixel == 0 {
                    continue;
                }
                let pal = ((color & 0x0F) * 4 + usize::from(pixel)) & 0xFF;
                put_pixel(&mut self.fb, vx as u32, vy as u32, self.palette_rgb[pal]);
            }
        }
    }

    fn draw_sprites(&mut self) {
        for i in (0..0x400).step_by(4) {
            let flags = self.spriteram[i + 2];
            let y =
                i32::from(256u16.wrapping_sub(u16::from(self.spriteram[i])).wrapping_sub(8) as u8);
            let raw_code = self.spriteram[i + 1];
            let mut x = i32::from(self.spriteram[i + 3].wrapping_sub(8));
            let mut xflip = (flags & 0x80) != 0;
            let yflip = (raw_code & 0x80) != 0;
            let color = usize::from(flags & 0x0F);
            let code = usize::from(raw_code & 0x7F) | (usize::from(flags & 0x30) << 3);

            if self.flip_screen {
                x = 256 - 16 - x;
                xflip = !xflip;
            }

            let dst_y = y - VIS_MIN_Y;
            let tile = self.spr_gfx.tile(code);
            for ty in 0..16i32 {
                let py = dst_y + ty;
                if !(0..VIS_H as i32).contains(&py) {
                    continue;
                }
                let sy = if yflip { 15 - ty } else { ty } as usize;
                for tx in 0..16i32 {
                    let px_x = x + tx;
                    if !(0..VIS_W as i32).contains(&px_x) {
                        continue;
                    }
                    let sx = if xflip { 15 - tx } else { tx } as usize;
                    let pixel = tile[sy * 16 + sx];
                    if pixel == 0 {
                        continue;
                    }
                    let pal = (color * 4 + usize::from(pixel)) & 0xFF;
                    put_pixel(&mut self.fb, px_x as u32, py as u32, self.palette_rgb[pal]);
                }
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette_rgb[0x100]);
        self.draw_bg(1, true);
        self.draw_sprites();
        self.draw_bg(0, false);
        self.draw_fg(0, (VIS_W as i32) - 1, false);
        self.draw_fg(0, 16, true);
        self.draw_fg((VIS_W as i32) - 17, (VIS_W as i32) - 1, true);
    }
}

impl ArcadeDriver for DdayJlcDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Jaleco D-Day: Dual Z80 @ 3 MHz, i8257 DMA, 2x AY-3-8910, 256x224 ROT90".to_string()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let (p1, p2, sys, dsw1, dsw2) = self.build_ports(input);
        let main_total = scale_cycles(FRAME_CYCLES, self.cpu_speed_percent);
        let audio_total = FRAME_CYCLES;

        self.ay1.begin_frame();
        self.ay2.begin_frame();

        let mut prev_main = 0u64;
        let mut prev_audio = 0u64;
        for slice in 0..SLICES_PER_FRAME {
            let next_main = (main_total * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let main_budget = next_main - prev_main;
            prev_main = next_main;

            let target_main =
                self.main_cpu.cycles() + main_budget.saturating_sub(self.main_cycle_carry);
            let mut main_bus = MainBus {
                main_rom: &self.main_rom,
                terrain_rom: &self.terrain_rom,
                main_ram: &mut self.main_ram,
                spriteram: &mut self.spriteram,
                videoram: &mut self.videoram,
                bgvram: &mut self.bgvram,
                dma: &mut self.dma,
                soundlatch: &mut self.soundlatch,
                char_bank: &mut self.char_bank,
                bg_scroll_x: &mut self.bg_scroll_x,
                bgadr: &mut self.bgadr,
                rom_bank: &mut self.rom_bank,
                flip_screen: &mut self.flip_screen,
                main_nmi_enable: &mut self.main_nmi_enable,
                sound_irq_clock: &mut self.sound_irq_clock,
                sound_irq_pending: &mut self.sound_irq_pending,
                prot_addr: &mut self.prot_addr,
                p1,
                p2,
                sys,
                dsw1,
                dsw2,
            };
            self.main_cpu.run(&mut main_bus, target_main);
            self.main_cycle_carry = self.main_cpu.cycles().saturating_sub(target_main);

            let next_audio = (audio_total * (slice as u64 + 1)) / (SLICES_PER_FRAME as u64);
            let audio_budget = next_audio - prev_audio;
            prev_audio = next_audio;

            let audio_start = self.audio_cpu.cycles();
            let target_audio = audio_start + audio_budget.saturating_sub(self.audio_cycle_carry);
            let mut audio_bus = AudioBus {
                audio_rom: &self.audio_rom,
                audio_ram: &mut self.audio_ram,
                soundlatch: self.soundlatch,
                sound_nmi_enable: &mut self.sound_nmi_enable,
                irq_pending: &mut self.sound_irq_pending,
                ay1: &mut self.ay1,
                ay2: &mut self.ay2,
            };
            self.audio_cpu.run(&mut audio_bus, target_audio);
            self.audio_cycle_carry = self.audio_cpu.cycles().saturating_sub(target_audio);
            let audio_ran = self.audio_cpu.cycles().saturating_sub(audio_start).max(1);

            self.ay1.step_cpu_cycles(
                audio_ran,
                CPU_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
            self.ay2.step_cpu_cycles(
                audio_ran,
                CPU_CLOCK_HZ,
                u64::from(DEFAULT_SAMPLE_RATE),
                render_audio,
            );
        }

        // VBLANK NMI pulse on enabled CPUs.
        if self.main_nmi_enable {
            self.main_cpu.nmi();
        }
        if self.sound_nmi_enable {
            self.audio_cpu.nmi();
        }

        if render_video {
            self.render_video();
        }

        let out_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ, &mut self.audio_frac);
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_mono(&self.ay1.buf, route(0.50, ssg(10_000.0)));
            self.mixer.mix_resampled_mono(&self.ay2.buf, route(0.50, ssg(10_000.0)));
        }
        self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.audio_cpu.reset();
        self.main_ram.fill(0);
        self.spriteram.fill(0);
        self.videoram.fill(0);
        self.bgvram.fill(0);
        self.audio_ram.fill(0);
        self.dma.reset();
        self.soundlatch = 0;
        self.char_bank = 0;
        self.bg_scroll_x = 0;
        self.bgadr = 0;
        self.rom_bank = 0;
        self.flip_screen = false;
        self.main_nmi_enable = false;
        self.sound_nmi_enable = false;
        self.sound_irq_clock = false;
        self.sound_irq_pending = false;
        self.prot_addr = 0;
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
        io.section(*b"DDJL", 1, |io, _| {
            self.main_cpu.state(io);
            self.audio_cpu.state(io);
            self.main_ram.state(io);
            self.spriteram.state(io);
            self.videoram.state(io);
            self.bgvram.state(io);
            self.audio_ram.state(io);
            self.dma.state(io);
            self.soundlatch.state(io);
            self.char_bank.state(io);
            self.bg_scroll_x.state(io);
            self.bgadr.state(io);
            let mut bank_u8 = self.rom_bank as u8;
            bank_u8.state(io);
            if io.loading() {
                self.rom_bank = usize::from(bank_u8).min(2);
            }
            self.flip_screen.state(io);
            self.main_nmi_enable.state(io);
            self.sound_nmi_enable.state(io);
            self.sound_irq_clock.state(io);
            self.sound_irq_pending.state(io);
            self.prot_addr.state(io);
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
