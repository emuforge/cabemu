//! Capcom Legendary Wings / Section Z / Trojan / Avengers / Fire Ball (`lwings`) board driver.
//!
//! Hardware architecture derived from audited MAME `mame0289`
//! (`src/mame/capcom/lwings.cpp`, BSD-3-Clause, copyright Paul Leaman).
//!
//! - Main CPU: Z80 at 6.0 MHz (`lwings`, `avengers`, `fball`) or 3.0 MHz (`sectionz`, `trojan`),
//!   16 KiB ROM banking at `$8000-$BFFF`, mid-screen IRQ at scanline 128, masked VBlank NMI at
//!   scanline 248.
//! - Sound CPU: Z80 at 3.0 MHz + 2x YM2203 at 1.5 MHz (`sectionz`, `lwings`, `trojan`, `avengers`),
//!   plus secondary ADPCM Z80 + OKI MSM5205 on `trojan`/`avengers`, or OKI6295 on `fball`.
//! - Protection MCU: Intel 8751 (`forge-mcs51`) at 6.0 MHz on `avengers` / `buraiken`.
//! - Video: 256x240 (`384x282` @ `55.405 Hz`, visible y `8..248`), 32x32 8x8 2bpp FG, 32x32
//!   16x16 4bpp column-major scrolling BG1, optional ROM-based 16x16 4bpp BG2 (`trojan`/`avengers`),
//!   96 buffered 16x16 4bpp sprites, 1024-entry `RGBx_444` palette RAM.

use cab_rom::{LoadedRomSet, Orientation, RomSetDesc};
use cab_sched::levels::{MSM5205, MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer, Palette};
use forge_mcs51::{Bus as Mcs51Bus, Cpu as Mcs51Cpu, Model as Mcs51Model};
use forge_msm5205::Msm5205;
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    DecodedGfx, GfxLayout, LineGrid, OpnIrqMode, OpnMapKind, OpnSoundBoard, OpnSoundConfig,
    capcom_rgb444_rg_b, scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};

/// Board driver identifier for Legendary Wings / Section Z / Trojan / Avengers / Fire Ball.
pub const DRIVER_ID: &str = "lwings";

const SCREEN_W: u32 = 256;
const SCREEN_H: u32 = 240;
const SOUND_CLOCK_HZ: u64 = 3_000_000;
const YM_CLOCK_HZ: u64 = 1_500_000;
const MSM_CLOCK_HZ: u64 = 384_000;
const OKI_CLOCK_HZ: u64 = 1_000_000;
const MCU_OSC_HZ: u64 = 6_000_000;
/// Turns the main CPU and the Avengers MCU take in each line.
const MCU_SLICES_PER_LINE: u64 = 16;
const REFRESH_HZ: f64 = 6_000_000.0 / (384.0 * 282.0);
const TOTAL_SCANLINES: usize = 282;
const VBLANK_LINE: u32 = 248;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LwingsVariant {
    SectionZ,
    Lwings,
    Trojan,
    Avengers,
    Fball,
}

fn classify_variant(shortname: &str) -> LwingsVariant {
    if shortname.starts_with("sectionz") {
        LwingsVariant::SectionZ
    } else if shortname.starts_with("trojan") {
        LwingsVariant::Trojan
    } else if shortname.starts_with("avengers") || shortname == "buraiken" {
        LwingsVariant::Avengers
    } else if shortname == "fball" {
        LwingsVariant::Fball
    } else {
        LwingsVariant::Lwings
    }
}

struct LwingsMainBus<'a> {
    drv: &'a mut LwingsDriver,
    input: &'a FrameInput,
    in_vblank: bool,
}

impl LwingsMainBus<'_> {
    fn read_service(&self) -> u8 {
        let mut v = 0xFFu8;
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        if p1.has(ArcadePad::START) {
            v &= !0x01;
        }
        if p2.has(ArcadePad::START) {
            v &= !0x02;
        }
        if self.drv.variant == LwingsVariant::SectionZ {
            if p2.has(ArcadePad::COIN) {
                v &= !0x40;
            }
            if p1.has(ArcadePad::COIN) {
                v &= !0x80;
            }
        } else {
            if p1.has(ArcadePad::COIN) {
                v &= !0x40;
            }
            if p2.has(ArcadePad::COIN) {
                v &= !0x80;
            }
        }
        v
    }

    fn read_player(&self, idx: usize) -> u8 {
        let p = self.input.pads[idx];
        let mut v = 0xFFu8;
        if p.has(ArcadePad::RIGHT) {
            v &= !0x01;
        }
        if p.has(ArcadePad::LEFT) {
            v &= !0x02;
        }
        if p.has(ArcadePad::DOWN) {
            v &= !0x04;
        }
        if p.has(ArcadePad::UP) {
            v &= !0x08;
        }
        if p.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if p.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        v
    }
}

impl Z80Bus for LwingsMainBus<'_> {
    /// Avengers adds a wait state to each memory cycle and each M1 (the board's MREQ/WAIT
    /// wiremods that keep the Z80 in step with the MCU; MAME `lwings.cpp` `avengers`).
    fn has_waits(&self) -> bool {
        self.drv.variant == LwingsVariant::Avengers
    }

    fn refresh(&mut self, _at: u64) -> u32 {
        1
    }

    fn memory_waits(&mut self) -> u32 {
        1
    }

    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.drv.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0xBFFF => {
                let off = 0x10000
                    + usize::from(self.drv.rom_bank & 3) * 0x4000
                    + usize::from(addr & 0x3FFF);
                self.drv.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0xC000..=0xDDFF => self.drv.work_ram[usize::from(addr - 0xC000)],
            0xDE00..=0xDF7F => self.drv.spr_ram[usize::from(addr - 0xDE00)],
            0xDF80..=0xDFFF => self.drv.work_ram_hi[usize::from(addr - 0xDF80)],
            0xE000..=0xE7FF => self.drv.fg_ram[usize::from(addr - 0xE000)],
            0xE800..=0xEFFF => self.drv.bg1_ram[usize::from(addr - 0xE800)],
            0xF808 => self.read_service(),
            0xF809 => self.read_player(0),
            0xF80A => self.read_player(1),
            0xF80B => match self.drv.variant {
                LwingsVariant::Trojan | LwingsVariant::Avengers => self.drv.dswb,
                _ => self.drv.dswa,
            },
            0xF80C => match self.drv.variant {
                LwingsVariant::Trojan | LwingsVariant::Avengers => self.drv.dswa,
                LwingsVariant::Fball => 0xFF,
                _ => self.drv.dswb,
            },
            0xF80D => match self.drv.variant {
                LwingsVariant::Avengers => self.drv.mcu_latch[2],
                LwingsVariant::Fball => self.read_player(2),
                _ => 0xFF,
            },
            0xF80E if self.drv.variant == LwingsVariant::Fball => self.read_player(3),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xDDFF => self.drv.work_ram[usize::from(addr - 0xC000)] = val,
            0xDE00..=0xDF7F => self.drv.spr_ram[usize::from(addr - 0xDE00)] = val,
            0xDF80..=0xDFFF => self.drv.work_ram_hi[usize::from(addr - 0xDF80)] = val,
            0xE000..=0xE7FF => self.drv.fg_ram[usize::from(addr - 0xE000)] = val,
            0xE800..=0xEFFF => self.drv.bg1_ram[usize::from(addr - 0xE800)] = val,
            0xF000..=0xF3FF => {
                let idx = usize::from(addr & 0x3FF);
                self.drv.pal_hi[idx] = val;
                let c = capcom_rgb444_rg_b(self.drv.pal_hi[idx], self.drv.pal_lo[idx]);
                self.drv.palette.set_rgb(idx, c[0], c[1], c[2]);
            }
            0xF400..=0xF7FF => {
                let idx = usize::from(addr & 0x3FF);
                self.drv.pal_lo[idx] = val;
                let c = capcom_rgb444_rg_b(self.drv.pal_hi[idx], self.drv.pal_lo[idx]);
                self.drv.palette.set_rgb(idx, c[0], c[1], c[2]);
            }
            0xF800..=0xF801
                if matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) =>
            {
                self.drv.scroll_x[usize::from(addr & 1)] = val;
            }
            0xF802..=0xF803
                if matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) =>
            {
                self.drv.scroll_y[usize::from(addr & 1)] = val;
            }
            0xF804
                if matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) =>
            {
                self.drv.bg2_scrollx = val;
            }
            0xF805
                if matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) =>
            {
                self.drv.bg2_image = val;
            }
            0xF808 => {
                if matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) {
                    if self.in_vblank {
                        self.drv.spr_buf.copy_from_slice(&self.drv.spr_ram);
                    }
                } else {
                    self.drv.scroll_x[0] = val;
                }
            }
            0xF809 => match self.drv.variant {
                LwingsVariant::Avengers => {
                    self.drv.mcu_latch[0] = val;
                    self.drv.mcu_int0_pending = true;
                }
                LwingsVariant::Trojan => {}
                _ => self.drv.scroll_x[1] = val,
            },
            0xF80A..=0xF80B
                if !matches!(self.drv.variant, LwingsVariant::Trojan | LwingsVariant::Avengers) =>
            {
                self.drv.scroll_y[usize::from(addr & 1)] = val;
            }
            0xF80C => match self.drv.variant {
                LwingsVariant::Avengers => self.drv.mcu_latch[1] = val,
                LwingsVariant::Fball => self.drv.fball_soundlatch = val,
                _ => self.drv.sound.write_latch(val),
            },
            0xF80D => match self.drv.variant {
                LwingsVariant::Trojan | LwingsVariant::Avengers => {
                    self.drv.adpcm_latch = val;
                }
                _ => {
                    if self.in_vblank {
                        self.drv.spr_buf.copy_from_slice(&self.drv.spr_ram);
                    }
                }
            },
            0xF80E => {
                self.drv.flip_screen = (val & 1) == 0;
                self.drv.rom_bank = (val >> 1) & 3;
                self.drv.nmi_mask = (val & 0x08) != 0;
                self.drv.spr_bank = (val >> 4) & 1;
                let snd_rst = (val & 0x20) != 0;
                self.drv.sound.set_reset(snd_rst);
                if self.drv.variant == LwingsVariant::Fball && snd_rst {
                    self.drv.fball_snd_cpu.reset();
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
        self.drv.main_irq_pending
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        self.drv.main_irq_pending = false;
        0xFF
    }
}

struct AdpcmBus<'a> {
    rom: &'a [u8],
    latch: u8,
    msm: &'a mut Msm5205,
    irq_pending: &'a mut bool,
}

impl Z80Bus for AdpcmBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF)
    }

    fn write(&mut self, _addr: u16, _val: u8, _at: u64) {}

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        if (port & 0xFF) == 0x00 { self.latch } else { 0xFF }
    }

    fn output(&mut self, port: u16, val: u8, _at: u64) -> u32 {
        if (port & 0xFF) == 0x01 {
            self.msm.set_s1_s2((val & 0x40) != 0, false);
            self.msm.set_reset((val & 0x80) != 0);
            self.msm.write_data(val & 0x0F);
        }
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

struct FballSoundBus<'a> {
    rom: &'a [u8],
    ram: &'a mut [u8; 0x800],
    oki: &'a mut Oki6295,
    oki_window: &'a mut [u8; 0x40000],
    oki_rom: &'a [u8],
    oki_bank: &'a mut u8,
    soundlatch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for FballSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000 => self.soundlatch,
            0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)],
            0xE000 => self.oki.read_status(),
            _ => 0xFF,
        }
    }

    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xA000 => {
                let bank = (val >> 1) & 7;
                *self.oki_bank = bank;
                let base = usize::from(bank) * 0x20000;
                if base + 0x20000 <= self.oki_rom.len() {
                    self.oki_window[0x20000..0x40000]
                        .copy_from_slice(&self.oki_rom[base..base + 0x20000]);
                }
            }
            0xC000..=0xC7FF => self.ram[usize::from(addr & 0x7FF)] = val,
            0xE000 => self.oki.write(val, self.oki_window),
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

struct AvengersMcuBus<'a> {
    rom: &'a [u8],
    mcu_latch: &'a mut [u8; 3],
    mcu_data: &'a mut [u8; 2],
    mcu_control: &'a mut u8,
    mcu_int0_pending: &'a mut bool,
    sound: &'a mut OpnSoundBoard,
    vpos: u8,
}

impl Mcs51Bus for AvengersMcuBus<'_> {
    fn program(&mut self, address: u16, _at: u64) -> u8 {
        self.rom.get(usize::from(address & 0xFFF)).copied().unwrap_or(0xFF)
    }

    fn read_port(&mut self, port: u8, latch: u8, _at: u64) -> u8 {
        match port {
            0 => {
                if (*self.mcu_control & 0x80) == 0 {
                    self.mcu_latch[0]
                } else {
                    0xFF
                }
            }
            1 => self.vpos,
            2 => {
                if (*self.mcu_control & 0x80) == 0 {
                    self.mcu_latch[1]
                } else {
                    0xFF
                }
            }
            3 => {
                let mut v = latch;
                if *self.mcu_int0_pending {
                    v &= !0x04; // P3.2 = /INT0 active low
                } else {
                    v |= 0x04;
                }
                v
            }
            _ => latch,
        }
    }

    fn write_port(&mut self, port: u8, value: u8, _at: u64) {
        match port {
            0 => self.mcu_data[0] = value,
            2 => self.mcu_data[1] = value,
            3 => {
                if (*self.mcu_control & 0x40) == 0 && (value & 0x40) != 0 {
                    self.mcu_latch[2] = self.mcu_data[0];
                    self.sound.write_latch(self.mcu_data[1]);
                }
                if (*self.mcu_control & 0x80) != (value & 0x80) {
                    *self.mcu_int0_pending = false;
                }
                *self.mcu_control = value;
            }
            _ => {}
        }
    }

    fn int0(&mut self, _at: u64) -> bool {
        *self.mcu_int0_pending
    }
}

/// Legendary Wings / Section Z / Trojan / Avengers / Fire Ball arcade board driver.
pub struct LwingsDriver {
    desc: &'static RomSetDesc,
    variant: LwingsVariant,
    main_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    fball_snd_rom: Vec<u8>,
    fball_oki_rom: Vec<u8>,
    bg2_map_rom: Vec<u8>,
    chars_gfx: DecodedGfx,
    bg1_gfx: DecodedGfx,
    spr_gfx: DecodedGfx,
    bg2_gfx: Option<DecodedGfx>,

    main_cpu: Z80Cpu,
    adpcm_cpu: Z80Cpu,
    fball_snd_cpu: Z80Cpu,
    mcu_cpu: Mcs51Cpu,
    sound: OpnSoundBoard,

    work_ram: [u8; 0x1E00],
    spr_ram: [u8; 0x180],
    spr_buf: [u8; 0x180],
    work_ram_hi: [u8; 0x80],
    fg_ram: [u8; 0x800],
    bg1_ram: [u8; 0x800],
    pal_hi: [u8; 0x400],
    pal_lo: [u8; 0x400],
    palette: Palette,

    scroll_x: [u8; 2],
    scroll_y: [u8; 2],
    bg2_scrollx: u8,
    bg2_image: u8,
    rom_bank: u8,
    spr_bank: u8,
    flip_screen: bool,
    nmi_mask: bool,
    main_irq_pending: bool,

    // Trojan / Avengers ADPCM
    adpcm_latch: u8,
    adpcm_irq_pending: bool,
    msm: Msm5205,
    msm_buf: Vec<i16>,

    // Avengers MCU
    mcu_latch: [u8; 3],
    mcu_data: [u8; 2],
    mcu_control: u8,
    mcu_int0_pending: bool,

    // Fire Ball OKI sound
    fball_snd_ram: [u8; 0x800],
    fball_soundlatch: u8,
    fball_snd_irq: bool,
    fball_oki_bank: u8,
    fball_oki_window: Box<[u8; 0x40000]>,
    oki: Oki6295,
    oki_clock_accum: u64,
    oki_buf: Vec<i16>,

    sample_frac: u64,
    mixer: AudioMixer,
    fb: Framebuffer,

    dswa: u8,
    dswb: u8,
    cpu_speed_percent: u32,
}

impl LwingsDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = classify_variant(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sound_rom = rom_set.region("soundcpu").unwrap_or(&[]).to_vec();
        let adpcm_rom = rom_set.region("adpcmcpu").unwrap_or(&[]).to_vec();
        let mut mcu_rom = rom_set.region("mcu").unwrap_or(&[]).to_vec();
        // The one dump of the Avengers 8751 (`av.13k`) has bit 7 of $0B84 flipped; the
        // instruction reads $02 (MAME `lwings.cpp` `AVENGERS_MCU` ROM_FILL).
        if mcu_rom.get(0x0B84) == Some(&0x82) {
            mcu_rom[0x0B84] = 0x02;
        }
        let fball_oki_rom = rom_set.region("oki").unwrap_or(&[]).to_vec();
        let bg2_map_rom = rom_set.region("gfx5").unwrap_or(&[]).to_vec();

        let g1 = rom_set.region("gfx1").unwrap_or(&[]);
        let char_layout = GfxLayout {
            width: 8,
            height: 8,
            plane_offsets: &[0, 4],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112],
            char_increment: 128,
        };
        let chars_gfx = DecodedGfx::decode_count(g1, &char_layout, g1.len() / 16);

        let g2 = rom_set.region("gfx2").unwrap_or(&[]);
        let q2 = (g2.len() * 8) / 4;
        let bg1_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[q2 * 3, q2 * 2, q2, 0],
            x_offsets: &[0, 1, 2, 3, 4, 5, 6, 7, 128, 129, 130, 131, 132, 133, 134, 135],
            y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
            char_increment: 256,
        };
        let bg1_gfx = DecodedGfx::decode_count(g2, &bg1_layout, g2.len() / 128);

        let g3 = rom_set.region("gfx3").unwrap_or(&[]);
        let h3 = (g3.len() * 8) / 2;
        let spr_layout = GfxLayout {
            width: 16,
            height: 16,
            plane_offsets: &[h3 + 4, h3, 4, 0],
            x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
            y_offsets: &[0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240],
            char_increment: 512,
        };
        let spr_gfx = DecodedGfx::decode_count(g3, &spr_layout, g3.len() / 128);

        let bg2_gfx = rom_set.region("gfx4").map(|g4| {
            let h4 = (g4.len() * 8) / 2;
            let bg2_layout = GfxLayout {
                width: 16,
                height: 16,
                plane_offsets: &[h4, h4 + 4, 0, 4],
                x_offsets: &[0, 1, 2, 3, 8, 9, 10, 11, 256, 257, 258, 259, 264, 265, 266, 267],
                y_offsets: &[
                    0, 16, 32, 48, 64, 80, 96, 112, 128, 144, 160, 176, 192, 208, 224, 240,
                ],
                char_increment: 512,
            };
            DecodedGfx::decode_count(g4, &bg2_layout, g4.len() / 128)
        });

        let mut fball_oki_window = Box::new([0u8; 0x40000]);
        if !fball_oki_rom.is_empty() {
            let n = fball_oki_rom.len().min(0x20000);
            fball_oki_window[..n].copy_from_slice(&fball_oki_rom[..n]);
            fball_oki_window[0x20000..0x20000 + n].copy_from_slice(&fball_oki_rom[..n]);
        }

        let sound = OpnSoundBoard::new(
            sound_rom.clone(),
            OpnSoundConfig {
                cpu_clock_hz: SOUND_CLOCK_HZ,
                ym_clock_hz: YM_CLOCK_HZ,
                refresh_hz: REFRESH_HZ,
                map_kind: OpnMapKind::Standard,
                irq_mode: OpnIrqMode::Periodic(4),
                ym_readable: false,
                avengers_ack: variant == LwingsVariant::Avengers,
                fm_route: 0.10,
                ssg_route: 0.20,
            },
        );

        let (def_a, def_b) = match variant {
            LwingsVariant::SectionZ => (0xFF, 0x3F),
            LwingsVariant::Lwings => (0xFF, 0xFF),
            LwingsVariant::Trojan | LwingsVariant::Avengers => (0xFF, 0xFF),
            // Fire Ball's one DIP bank: its test switch (bit 7) is active high, off by default
            // (MAME `lwings.cpp` `fball` DSWA).
            LwingsVariant::Fball => (0x6D, 0xFF),
        };

        let mut drv = Self {
            desc: rom_set.desc,
            variant,
            main_rom,
            adpcm_rom,
            mcu_rom,
            fball_snd_rom: sound_rom,
            fball_oki_rom,
            bg2_map_rom,
            chars_gfx,
            bg1_gfx,
            spr_gfx,
            bg2_gfx,
            main_cpu: crate::z80::power_on(),
            adpcm_cpu: crate::z80::power_on(),
            fball_snd_cpu: crate::z80::power_on(),
            mcu_cpu: Mcs51Cpu::new(Mcs51Model::I8751),
            sound,
            work_ram: [0; 0x1E00],
            spr_ram: [0; 0x180],
            spr_buf: [0; 0x180],
            work_ram_hi: [0; 0x80],
            fg_ram: [0; 0x800],
            bg1_ram: [0; 0x800],
            pal_hi: [0; 0x400],
            pal_lo: [0; 0x400],
            palette: Palette::new(1024),
            scroll_x: [0; 2],
            scroll_y: [0; 2],
            bg2_scrollx: 0,
            bg2_image: 0,
            rom_bank: 0,
            spr_bank: 0,
            flip_screen: false,
            nmi_mask: false,
            main_irq_pending: false,
            adpcm_latch: 0,
            adpcm_irq_pending: false,
            msm: Msm5205::new(),
            msm_buf: Vec::with_capacity(256),
            mcu_latch: [0; 3],
            mcu_data: [0; 2],
            mcu_control: 0xFF,
            mcu_int0_pending: false,
            fball_snd_ram: [0; 0x800],
            fball_soundlatch: 0,
            fball_snd_irq: false,
            fball_oki_bank: 0,
            fball_oki_window,
            oki: Oki6295::new(true),
            oki_clock_accum: 0,
            oki_buf: Vec::with_capacity(256),
            sample_frac: 0,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            fb: Framebuffer::new(SCREEN_W, SCREEN_H),
            dswa: def_a,
            dswb: def_b,
            cpu_speed_percent: config.cpu_speed_percent,
        };
        drv.apply_config(config);
        Ok(drv)
    }

    fn main_clock_hz(&self) -> u64 {
        match self.variant {
            LwingsVariant::SectionZ | LwingsVariant::Trojan => 3_000_000,
            LwingsVariant::Lwings | LwingsVariant::Avengers | LwingsVariant::Fball => 6_000_000,
        }
    }

    fn is_trojan_video(&self) -> bool {
        matches!(self.variant, LwingsVariant::Trojan | LwingsVariant::Avengers)
    }

    fn rebuild_palette(&mut self) {
        for i in 0..1024 {
            let c = capcom_rgb444_rg_b(self.pal_hi[i], self.pal_lo[i]);
            self.palette.set_rgb(i, c[0], c[1], c[2]);
        }
    }

    fn render_bg2(&mut self) {
        let Some(ref bg2_gfx) = self.bg2_gfx else { return };
        if self.bg2_map_rom.is_empty() {
            return;
        }
        let mask = self.bg2_map_rom.len() - 1;
        let sx = i32::from(self.bg2_scrollx);
        for py in 0..SCREEN_H as i32 {
            let screen_y = if self.flip_screen { 247 - py } else { py + 8 };
            let map_y = screen_y & 255;
            let row = (map_y >> 4) as usize;
            let fine_y = (map_y & 15) as usize;
            for px in 0..SCREEN_W as i32 {
                let screen_x = if self.flip_screen { 255 - px } else { px };
                let map_x = (screen_x + sx) & 511;
                let col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;
                let base_idx = (row * 0x800) | (col * 2);
                let tidx = (base_idx + usize::from(self.bg2_image) * 0x20) & mask;
                let code_lo = usize::from(self.bg2_map_rom[tidx]);
                let color_byte = self.bg2_map_rom[(tidx + 1) & mask];
                let code = code_lo + (usize::from(color_byte & 0x80) << 1);
                let color = usize::from(color_byte & 7);
                let fx = (color_byte & 0x10) != 0;
                let fy = (color_byte & 0x20) != 0;
                let tx = if fx { 15 - fine_x } else { fine_x };
                let ty = if fy { 15 - fine_y } else { fine_y };
                let pen = bg2_gfx.tile(code)[ty * 16 + tx];
                self.fb.put_pixel_prio(px, py, self.palette.get(color * 16 + usize::from(pen)), 1);
            }
        }
    }

    fn render_bg1(&mut self, trojan_mode: bool, front_pass: bool) {
        let sx = (i32::from(self.scroll_x[0]) | (i32::from(self.scroll_x[1]) << 8)) & 511;
        let sy = (i32::from(self.scroll_y[0]) | (i32::from(self.scroll_y[1]) << 8)) & 511;
        let pal_base = if trojan_mode { 256usize } else { 0usize };
        let prio = if front_pass { 4u8 } else { 2u8 };

        for py in 0..SCREEN_H as i32 {
            let screen_y = if self.flip_screen { 247 - py } else { py + 8 };
            let map_y = (screen_y + sy) & 511;
            let row = (map_y >> 4) as usize;
            let fine_y = (map_y & 15) as usize;
            for px in 0..SCREEN_W as i32 {
                let screen_x = if self.flip_screen { 255 - px } else { px };
                let map_x = (screen_x + sx) & 511;
                let col = (map_x >> 4) as usize;
                let fine_x = (map_x & 15) as usize;
                let tidx = col * 32 + row; // TILEMAP_SCAN_COLS
                let code_lo = usize::from(self.bg1_ram[tidx]);
                let attr = self.bg1_ram[tidx + 0x400];
                let code = code_lo + (usize::from(attr & 0xE0) << 3);
                let color = usize::from(attr & 7);
                let (fx, fy, group) = if trojan_mode {
                    ((attr & 0x10) != 0, false, (attr >> 3) & 1)
                } else {
                    ((attr & 0x08) != 0, (attr & 0x10) != 0, 0)
                };
                if trojan_mode && front_pass && group == 0 {
                    continue;
                }
                let tx = if fx { 15 - fine_x } else { fine_x };
                let ty = if fy { 15 - fine_y } else { fine_y };
                let pen = self.bg1_gfx.tile(code)[ty * 16 + tx];
                if trojan_mode {
                    if front_pass {
                        if !(7..=11).contains(&pen) {
                            continue;
                        }
                    } else if pen == 0 || (group == 1 && (7..=11).contains(&pen)) {
                        continue;
                    }
                }
                self.fb.put_pixel_prio(
                    px,
                    py,
                    self.palette.get(pal_base + color * 16 + usize::from(pen)),
                    prio,
                );
            }
        }
    }

    fn render_sprites(&mut self) {
        let trojan_mode = self.is_trojan_video();
        let pal_base = if trojan_mode { 640usize } else { 384usize };
        let is_horizontal = self.desc.screen.orientation == Orientation::Horizontal;

        let mut offs = self.spr_buf.len() - 4;
        loop {
            let attr = self.spr_buf[offs + 1];
            let mut sx = i32::from(self.spr_buf[offs + 3]) - 0x100 * i32::from(attr & 1);
            let mut sy = i32::from(self.spr_buf[offs + 2]);
            if sy > 0xF8 {
                sy -= 0x100;
            }
            let (code, color, mut fx, mut fy) = if trojan_mode {
                let b7 = usize::from((attr >> 7) & 1);
                let b5 = usize::from((attr >> 5) & 1);
                let b6 = usize::from((attr >> 6) & 1);
                let c = usize::from(self.spr_buf[offs]) | (((b7 << 2) | (b5 << 1) | b6) << 8);
                let col = usize::from((attr & 0x0E) >> 1);
                let (x, y) = if is_horizontal {
                    ((attr & 0x10) != 0, true)
                } else {
                    (false, (attr & 0x10) == 0)
                };
                (c, col, x, y)
            } else {
                let c = usize::from(self.spr_buf[offs])
                    | (usize::from(attr & 0xC0) << 2)
                    | (usize::from(self.spr_bank) * 0x400);
                let col = usize::from((attr & 0x38) >> 3);
                ((c), col, (attr & 0x02) != 0, (attr & 0x04) != 0)
            };

            if self.flip_screen {
                sx = 240 - sx;
                sy = 240 - sy;
                fx = !fx;
                fy = !fy;
            }
            let dy = sy - 8;
            if sx > -16 && sx < SCREEN_W as i32 && dy > -16 && dy < SCREEN_H as i32 {
                let pixels = self.spr_gfx.tile(code);
                self.fb.blit_indexed(
                    sx,
                    dy,
                    16,
                    16,
                    pixels,
                    &self.palette,
                    pal_base + color * 16,
                    Some(15),
                    fx,
                    fy,
                    3,
                );
            }
            if offs == 0 {
                break;
            }
            offs -= 4;
        }
    }

    fn render_fg(&mut self) {
        let pal_base = if self.is_trojan_video() { 768usize } else { 512usize };
        for row in 0..32usize {
            for col in 0..32usize {
                let tidx = row * 32 + col;
                let code_lo = usize::from(self.fg_ram[tidx]);
                let attr = self.fg_ram[tidx + 0x400];
                let code = code_lo + (usize::from(attr & 0xC0) << 2);
                let color = usize::from(attr & 0x0F);
                let mut fx = (attr & 0x10) != 0;
                let mut fy = (attr & 0x20) != 0;
                let (dx, dy) = if self.flip_screen {
                    fx = !fx;
                    fy = !fy;
                    (((31 - col) * 8) as i32, ((31 - row) * 8) as i32 - 8)
                } else {
                    ((col * 8) as i32, (row * 8) as i32 - 8)
                };
                if dy <= -8 || dy >= SCREEN_H as i32 {
                    continue;
                }
                let pixels = self.chars_gfx.tile(code);
                self.fb.blit_indexed(
                    dx,
                    dy,
                    8,
                    8,
                    pixels,
                    &self.palette,
                    pal_base + color * 4,
                    Some(3),
                    fx,
                    fy,
                    5,
                );
            }
        }
    }

    fn render_video(&mut self) {
        self.fb.clear(self.palette.get(0));
        if self.is_trojan_video() {
            self.render_bg2();
            self.render_bg1(true, false);
            self.render_sprites();
            self.render_bg1(true, true);
            self.render_fg();
        } else {
            self.render_bg1(false, false);
            self.render_sprites();
            self.render_fg();
        }
    }
}

impl ArcadeDriver for LwingsDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.variant {
            LwingsVariant::SectionZ => {
                "Z80 3MHz + Z80 3MHz + 2x YM2203 1.5MHz (Section Z)".to_owned()
            }
            LwingsVariant::Lwings => {
                "Z80 6MHz + Z80 3MHz + 2x YM2203 1.5MHz (Legendary Wings)".to_owned()
            }
            LwingsVariant::Trojan => {
                "Z80 3MHz + 2x Z80 3MHz + 2x YM2203 + MSM5205 (Trojan)".to_owned()
            }
            LwingsVariant::Avengers => {
                "Z80 6MHz + I8751 MCU + 2x Z80 3MHz + 2x YM2203 + MSM5205 (Avengers)".to_owned()
            }
            LwingsVariant::Fball => "Z80 6MHz + Z80 3MHz + OKI6295 1MHz (Fire Ball)".to_owned(),
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        let main_hz = self.main_clock_hz();
        let base_cycles = main_hz * 384 * TOTAL_SCANLINES as u64 / 6_000_000;
        let frame_cycles = scale_cycles(base_cycles, self.cpu_speed_percent);
        let grid = LineGrid::new(
            self.main_cpu.cycles(),
            frame_cycles,
            TOTAL_SCANLINES as u32,
            VBLANK_LINE,
        );
        let has_mcu = self.variant == LwingsVariant::Avengers && !self.mcu_rom.is_empty();
        let mcu_frame_cycles = ((MCU_OSC_HZ / 12) as f64 / REFRESH_HZ).round() as u64;

        let mut prev_mcu = 0u64;
        let mut mcu_done = 0u64;

        // Step scanline-by-scanline (282 scanlines) for exact V128 IRQ, V248 NMI, VBlank DMA, and MCU sync.
        for i in 0..TOTAL_SCANLINES {
            let scanline = grid.scanline(i as u32) as usize;
            let in_vblank = !(8..248).contains(&scanline);
            let live = grid.live(i as u32);
            if live && scanline == 128 {
                self.main_irq_pending = true;
            }
            if live && scanline == 248 && self.nmi_mask {
                self.main_cpu.nmi();
            }

            let target_abs = grid.line_end(i as u32);
            if !has_mcu {
                let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                let mut bus = LwingsMainBus { drv: self, input, in_vblank };
                cpu.run(&mut bus, target_abs);
                self.main_cpu = cpu;
                continue;
            }
            // The main CPU and the MCU take turns in slices of a line: the MCU answers a
            // command within the main CPU's polling loop (MAME runs them in lockstep then).
            let line_start = self.main_cpu.cycles();
            let mcu_rel_end = (mcu_frame_cycles * (i as u64 + 1)) / (TOTAL_SCANLINES as u64);
            for s in 1..=MCU_SLICES_PER_LINE {
                let main_target =
                    line_start + (target_abs.saturating_sub(line_start) * s) / MCU_SLICES_PER_LINE;
                {
                    let mut cpu = std::mem::replace(&mut self.main_cpu, crate::z80::power_on());
                    let mut bus = LwingsMainBus { drv: self, input, in_vblank };
                    crate::trace::run_z80(&mut cpu, &mut bus, main_target);
                    self.main_cpu = cpu;
                }
                let mcu_rel = prev_mcu + ((mcu_rel_end - prev_mcu) * s) / MCU_SLICES_PER_LINE;
                let mcu_delta = mcu_rel - mcu_done;
                mcu_done = mcu_rel;
                let mcu_target = self.mcu_cpu.cycles().saturating_add(mcu_delta);
                let mut mcu =
                    std::mem::replace(&mut self.mcu_cpu, Mcs51Cpu::new(Mcs51Model::I8751));
                let mut mbus = AvengersMcuBus {
                    rom: &self.mcu_rom,
                    mcu_latch: &mut self.mcu_latch,
                    mcu_data: &mut self.mcu_data,
                    mcu_control: &mut self.mcu_control,
                    mcu_int0_pending: &mut self.mcu_int0_pending,
                    sound: &mut self.sound,
                    vpos: (scanline & 0xFF) as u8,
                };
                mcu.run(&mut mbus, mcu_target);
                self.mcu_cpu = mcu;
            }
            prev_mcu = mcu_rel_end;
        }

        // Audio generation
        let hz_milli = (REFRESH_HZ * 1000.0).round() as u64;
        self.sample_frac += u64::from(DEFAULT_SAMPLE_RATE) * 1000;
        let out_frames = ((self.sample_frac / hz_milli) as usize).max(1);
        self.sample_frac %= hz_milli;
        self.mixer.begin_frame(out_frames);

        if self.variant == LwingsVariant::Fball {
            let acycles = ((SOUND_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
            let mut prev = 0u64;
            for slice in 0..4u64 {
                self.fball_snd_irq = true;
                let rel = (acycles * (slice + 1)) / 4;
                let d = rel - prev;
                prev = rel;
                let target = self.fball_snd_cpu.cycles().saturating_add(d);
                let mut cpu = std::mem::replace(&mut self.fball_snd_cpu, crate::z80::power_on());
                let mut bus = FballSoundBus {
                    rom: &self.fball_snd_rom,
                    ram: &mut self.fball_snd_ram,
                    oki: &mut self.oki,
                    oki_window: &mut self.fball_oki_window,
                    oki_rom: &self.fball_oki_rom,
                    oki_bank: &mut self.fball_oki_bank,
                    soundlatch: self.fball_soundlatch,
                    irq_pending: &mut self.fball_snd_irq,
                };
                cpu.run(&mut bus, target);
                self.fball_snd_cpu = cpu;
            }
            self.oki_buf.clear();
            self.oki_clock_accum += OKI_CLOCK_HZ * 1000;
            let oki_div = 132 * hz_milli;
            let oki_samples = (self.oki_clock_accum / oki_div) as usize;
            self.oki_clock_accum %= oki_div;
            for _ in 0..oki_samples {
                let s = self.oki.step_sample(&*self.fball_oki_window);
                if render_audio {
                    self.oki_buf.push(s);
                }
            }
            if render_audio && !self.oki_buf.is_empty() {
                self.mixer.mix_resampled_mono(&self.oki_buf, route(1.0, MSM6295));
            }
        } else {
            let opn_stereo = self.sound.step_frame(render_audio).to_vec();
            if render_audio && !opn_stereo.is_empty() {
                self.mixer.mix_resampled_stereo(&opn_stereo, 256);
            }

            // Trojan / Avengers ADPCM Z80 + MSM5205 (~4 kHz VCK -> ~72 ticks/frame)
            if !self.adpcm_rom.is_empty() {
                let adpcm_cycles = ((SOUND_CLOCK_HZ as f64) / REFRESH_HZ).round() as u64;
                let vck_ticks = ((MSM_CLOCK_HZ as f64 / 96.0) / REFRESH_HZ).round() as u64;
                self.msm_buf.clear();
                let mut prev = 0u64;
                for tick in 0..vck_ticks.max(1) {
                    let s = self.msm.step_vck();
                    if render_audio {
                        self.msm_buf.push(s);
                    }
                    self.adpcm_irq_pending = true;
                    let rel = (adpcm_cycles * (tick + 1)) / vck_ticks.max(1);
                    let d = rel - prev;
                    prev = rel;
                    let target = self.adpcm_cpu.cycles().saturating_add(d);
                    let mut acpu = std::mem::replace(&mut self.adpcm_cpu, crate::z80::power_on());
                    let mut abus = AdpcmBus {
                        rom: &self.adpcm_rom,
                        latch: self.adpcm_latch,
                        msm: &mut self.msm,
                        irq_pending: &mut self.adpcm_irq_pending,
                    };
                    acpu.run(&mut abus, target);
                    self.adpcm_cpu = acpu;
                }
                if render_audio && !self.msm_buf.is_empty() {
                    self.mixer.mix_resampled_mono(&self.msm_buf, route(0.50, MSM5205));
                }
            }
        }
        let _ = self.mixer.finish_frame(false);

        if render_video {
            self.render_video();
        }
    }

    fn reset(&mut self) {
        self.main_cpu.reset();
        self.adpcm_cpu.reset();
        self.fball_snd_cpu.reset();
        self.mcu_cpu.reset();
        self.sound.reset();
        self.work_ram.fill(0);
        self.spr_ram.fill(0);
        self.spr_buf.fill(0);
        self.work_ram_hi.fill(0);
        self.fg_ram.fill(0);
        self.bg1_ram.fill(0);
        self.pal_hi.fill(0);
        self.pal_lo.fill(0);
        self.palette = Palette::new(1024);
        self.scroll_x = [0; 2];
        self.scroll_y = [0; 2];
        self.bg2_scrollx = 0;
        self.bg2_image = 0;
        self.rom_bank = 0;
        self.spr_bank = 0;
        self.flip_screen = false;
        self.nmi_mask = false;
        self.main_irq_pending = false;
        self.adpcm_latch = 0;
        self.adpcm_irq_pending = false;
        self.msm.reset();
        self.mcu_latch = [0; 3];
        self.mcu_data = [0; 2];
        self.mcu_control = 0xFF;
        self.mcu_int0_pending = false;
        self.fball_snd_ram.fill(0);
        self.fball_soundlatch = 0;
        self.fball_snd_irq = false;
        self.fball_oki_bank = 0;
        self.oki.reset();
        self.oki_clock_accum = 0;
        self.sample_frac = 0;
        self.mixer.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_percent = config.cpu_speed_percent;
        if config.dip_a != 0 {
            self.dswa = config.dip_a;
        }
        if config.dip_b != 0 {
            self.dswb = config.dip_b;
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"LWIN", 1, |io, _| {
            self.main_cpu.state(io);
            self.adpcm_cpu.state(io);
            self.fball_snd_cpu.state(io);
            self.mcu_cpu.state(io);
            self.sound.state(io);
            self.work_ram.state(io);
            self.spr_ram.state(io);
            self.spr_buf.state(io);
            self.work_ram_hi.state(io);
            self.fg_ram.state(io);
            self.bg1_ram.state(io);
            self.pal_hi.state(io);
            self.pal_lo.state(io);
            self.scroll_x.state(io);
            self.scroll_y.state(io);
            self.bg2_scrollx.state(io);
            self.bg2_image.state(io);
            self.rom_bank.state(io);
            self.spr_bank.state(io);
            self.flip_screen.state(io);
            self.nmi_mask.state(io);
            self.main_irq_pending.state(io);
            self.adpcm_latch.state(io);
            self.adpcm_irq_pending.state(io);
            self.msm.state(io);
            self.mcu_latch.state(io);
            self.mcu_data.state(io);
            self.mcu_control.state(io);
            self.mcu_int0_pending.state(io);
            self.fball_snd_ram.state(io);
            self.fball_soundlatch.state(io);
            self.fball_snd_irq.state(io);
            self.fball_oki_bank.state(io);
            self.oki.state(io);
            self.oki_clock_accum.state(io);
            self.sample_frac.state(io);
            self.mixer.state(io);
            if io.loading() {
                self.rebuild_palette();
                let base = usize::from(self.fball_oki_bank & 7) * 0x20000;
                if base + 0x20000 <= self.fball_oki_rom.len() {
                    self.fball_oki_window[0x20000..0x40000]
                        .copy_from_slice(&self.fball_oki_rom[base..base + 0x20000]);
                }
            }
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.work_ram)
    }
}

/// Constructs a Legendary Wings / Section Z / Trojan / Avengers / Fire Ball board driver instance.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(LwingsDriver::new(rom_set, config)?))
}
