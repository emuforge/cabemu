//! Konami Twin16 (`GX687`, `GX785`, `GX808`, `GX870`, `GC903`, 1987-1989) arcade board driver.
//!
//! Supported games (14 sets across 3 parents + standalone Japan Twin16 releases):
//! - *Devil World* (`devilw`), *Majuu no Ohkoku* (`majuu`), *Dark Adventure* (`darkadv`)
//! - *Vulcan Venture* (`vulcan`, `vulcana`, `vulcanb`), *Gradius II: GOFER no Yabou*
//!   (`gradius2`, `gradius2a`, `gradius2b`)
//! - *The Final Round* (`fround`, `froundl` - single 68000 variant), *Hard Puncher* (`hpuncher`)
//! - *M.I.A.: Missing in Action* (`miaj`, 304x224)
//! - *Cue Brick* (`cuebrickj`, 304x224 with 32 KiB banked NVRAM)
//!
//! Hardware:
//! - Main CPU (CPU A): Motorola MC68000 @ 9.216 MHz (`18.432 MHz / 2`)
//! - Sub CPU (CPU B): Motorola MC68000 @ 9.216 MHz (absent on `fround` / `froundl`)
//! - Sound CPU: Zilog Z80 @ 3.579545 MHz
//! - Sound chips: Yamaha YM2151 OPM @ 3.579545 MHz, Konami K007232 dual-channel PCM @ 3.579545 MHz,
//!   NEC uPD7759C standalone ADPCM speech @ 640 kHz
//! - Video: Konami Twin16 video subsystem (`320x224` or `304x224` @ `60.606 Hz`), fixed text layer,
//!   2 scrolling 64x64 tilemap layers (dynamic `zipram` or banked `tiles` ROM), Twin16 sprite
//!   preprocessor + double-buffered sprites with shadow support, 1024-entry xBGR555 palette
//!
//! Derived from audited MAME `mame0289` `src/mame/konami/twin16.cpp`,
//! `src/mame/konami/twin16_v.cpp`, and `src/mame/konami/twin16_v.h` (`BSD-3-Clause`).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{K007232, UPD7759, YM2151, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_state::{StateIo, Stateful};
use forge_upd7759::Mode as Upd7759Mode;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use crate::konami::chips::{
    GfxBank, KonamiPalFormat, KonamiPalette, KonamiSurface, state_u16_slice,
};
use crate::konami::kmid8::common::{
    K007232Runner, Upd7759Runner, Ym2151Runner, frame_audio_samples, read_pad_with_stick,
    scale_cycles,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Static driver family identifier for Konami Twin16 boards.
pub const DRIVER_ID: &str = "twin16";

const MASTER_XTAL_HZ: f64 = 18_432_000.0;
const M68K_CLOCK_HZ: f64 = MASTER_XTAL_HZ / 2.0;
const Z80_CLOCK_HZ: f64 = 3_579_545.0;
const SOUND_CHIP_CLOCK_HZ: u32 = 3_579_545;
const UPD7759_CLOCK_HZ: u32 = 640_000;
const PIXEL_CLOCK_HZ: f64 = MASTER_XTAL_HZ / 3.0;
const HTOTAL: f64 = 384.0;
const VTOTAL: usize = 264;
const VBLANK_SCANLINE: usize = 240;
const REFRESH_HZ: f64 = PIXEL_CLOCK_HZ / (HTOTAL * VTOTAL as f64);

/// Sub-slices per scanline for dual-68000 interleaving (`264 * 4 = 1056` slices/frame,
/// `~64 kHz` effective quantum, matching MAME's `60 kHz` quantum for `devilw`).
const DUAL_CPU_SUB_SLICES: usize = 4;

/// Twin16 video register bit masks (`twin16_v.cpp`).
const TWIN16_SCREEN_FLIPY: u16 = 0x01;
const TWIN16_SCREEN_FLIPX: u16 = 0x02;
const TWIN16_TILE_FLIPY: u16 = 0x20;

/// Twin16 pixel priority flags (`twin16_v.cpp`).
const TWIN16_BG_OVER_SPRITES: u8 = 0x01;
const TWIN16_BG_NO_SHADOW: u8 = 0x02;
const TWIN16_SPRITE_OCCUPIED: u8 = 0x04;

/// Twin16 board variant controlling memory map, CPU count, video crop, and NVRAM.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Twin16Variant {
    /// `devilw`, `majuu`, `darkadv` (tight dual-68000 interleave).
    Devilw,
    /// `vulcan*`, `gradius2*`, `hpuncher` (standard dual-68000 Twin16).
    Twin16,
    /// `fround`, `froundl` (single 68000, separate banked `tiles` ROM).
    Fround,
    /// `miaj` (dual-68000 Twin16 with `304x224` visible crop).
    Miaj,
    /// `cuebrickj` (dual-68000 Twin16 with `304x224` crop and 32 KiB banked NVRAM).
    Cuebrickj,
}

impl Twin16Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "devilw" | "majuu" | "darkadv" => Self::Devilw,
            "fround" | "froundl" => Self::Fround,
            "miaj" => Self::Miaj,
            "cuebrickj" => Self::Cuebrickj,
            _ => Self::Twin16,
        }
    }

    const fn has_sub_cpu(self) -> bool {
        !matches!(self, Self::Fround)
    }

    const fn screen_origin_x(self) -> i32 {
        match self {
            Self::Miaj | Self::Cuebrickj => 8,
            _ => 0,
        }
    }

    const fn screen_width(self) -> u32 {
        match self {
            Self::Miaj | Self::Cuebrickj => 304,
            _ => 320,
        }
    }
}

/// Shared memory, video registers, interrupt latches, and I/O state accessed by CPU A and CPU B.
struct Twin16Shared {
    variant: Twin16Variant,
    shortname: &'static str,

    // ROM regions
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    data_rom: Vec<u8>,
    gfxrom: Vec<u8>,
    tiles_rom: Vec<u8>,

    // Shared & local 68000 RAM
    comram: Vec<u8>,
    main_work_ram: Vec<u8>,
    sub_work_ram: Vec<u8>,
    zipram: Vec<u8>,
    sprite_gfx_ram: Vec<u8>,

    // Cue Brick banked NVRAM (32 banks x 1 KiB = 32 KiB)
    nvram: Vec<u8>,
    nvram_bank: u8,

    // Video RAM
    fixram: Vec<u16>,
    videoram: [Vec<u16>; 2],
    spriteram: [Vec<u16>; 2],
    sprite_buffer: Vec<u16>,
    palette: KonamiPalette,

    // Video & CPU control registers
    cpua_register: u16,
    cpub_register: u16,
    gfx_bank: [u8; 4],
    gfxrom_bank: u8,
    video_register: u16,
    scrollx: [u16; 3],
    scrolly: [u16; 3],
    sprite_process_enable: bool,
    sprite_busy: u8,
    sprite_busy_slices: u16,
    need_process_spriteram: bool,
    sub_slices_per_line: u16,

    // Latched HOLD_LINE IRQ bitmasks (bit 5 = VBlank IPL 5, bit 6 = inter-CPU IPL 6)
    main_irq_mask: u8,
    sub_irq_mask: u8,
    main_irq_dirty: bool,
    sub_irq_dirty: bool,

    // Sound CPU interface
    sound_latch: u8,
    sound_irq_pending: bool,

    // Input ports & DIP switches
    port_system: u8,
    port_p1: u8,
    port_p2: u8,
    port_p3: u8,
    dsw1: u8,
    dsw2: u8,
    dsw3: u8,
}

impl Twin16Shared {
    fn reset(&mut self) {
        self.comram.fill(0);
        self.main_work_ram.fill(0);
        self.sub_work_ram.fill(0);
        self.zipram.fill(0);
        self.sprite_gfx_ram.fill(0);
        self.nvram_bank = 0;

        self.fixram.fill(0);
        self.videoram[0].fill(0);
        self.videoram[1].fill(0);
        self.spriteram[0].fill(0);
        self.spriteram[1].fill(0);
        self.sprite_buffer.fill(0xFFFF);
        self.palette.reset();

        self.cpua_register = 0;
        self.cpub_register = 0;
        self.gfx_bank = [0; 4];
        self.gfxrom_bank = 0;
        self.video_register = 0;
        self.scrollx = [0; 3];
        self.scrolly = [0; 3];
        self.sprite_process_enable = true;
        self.sprite_busy = 0;
        self.sprite_busy_slices = 0;
        self.need_process_spriteram = false;

        self.main_irq_mask = 0;
        self.sub_irq_mask = 0;
        self.main_irq_dirty = true;
        self.sub_irq_dirty = true;

        self.sound_latch = 0;
        self.sound_irq_pending = false;
    }

    #[inline]
    fn read_be_u16(slice: &[u8], byte_offset: usize) -> u16 {
        let off = byte_offset & !1;
        if off + 1 < slice.len() { u16::from_be_bytes([slice[off], slice[off + 1]]) } else { 0 }
    }

    #[inline]
    fn write_be_u16(slice: &mut [u8], byte_offset: usize, val: u16) {
        let off = byte_offset & !1;
        if off + 1 < slice.len() {
            let [hi, lo] = val.to_be_bytes();
            slice[off] = hi;
            slice[off + 1] = lo;
        }
    }

    #[inline]
    fn read_u16_ram_byte(ram: &[u16], byte_offset: usize) -> u8 {
        let word = ram.get(byte_offset >> 1).copied().unwrap_or(0);
        if (byte_offset & 1) == 0 { (word >> 8) as u8 } else { word as u8 }
    }

    #[inline]
    fn write_u16_ram_byte(ram: &mut [u16], byte_offset: usize, val: u8) {
        if let Some(slot) = ram.get_mut(byte_offset >> 1) {
            if (byte_offset & 1) == 0 {
                *slot = (*slot & 0x00FF) | (u16::from(val) << 8);
            } else {
                *slot = (*slot & 0xFF00) | u16::from(val);
            }
        }
    }

    fn set_sprite_timer(&mut self) {
        if self.sprite_busy != 0 {
            return;
        }
        self.sprite_busy = 1;
        // Busy for 4 scanlines (matches MAME twin16_v.cpp estimate).
        self.sprite_busy_slices = 4 * self.sub_slices_per_line;
    }

    fn tick_sprite_timer(&mut self) {
        if self.sprite_busy_slices > 0 {
            self.sprite_busy_slices -= 1;
            if self.sprite_busy_slices == 0 {
                self.sprite_busy = 0;
            }
        }
    }

    fn spriteram_process(&mut self) {
        let dx = self.scrollx[0];
        let dy = self.scrolly[0];

        self.set_sprite_timer();
        self.spriteram[0][0x1800..0x2000].fill(0xFFFF);

        let mut src = 0usize;
        while src < 0x1800 {
            let priority = self.spriteram[0][src];
            if (priority & 0x8000) != 0 {
                let dst = 0x1800 | (usize::from(priority & 0xFF) << 2);
                let xpos = (u32::from(self.spriteram[0][src + 4]) << 16)
                    | u32::from(self.spriteram[0][src + 5]);
                let ypos = (u32::from(self.spriteram[0][src + 6]) << 16)
                    | u32::from(self.spriteram[0][src + 7]);
                let attributes = 0x8000 | (self.spriteram[0][src + 2] & 0x03FF);

                self.spriteram[0][dst] = self.spriteram[0][src + 3];
                self.spriteram[0][dst + 1] = ((xpos >> 8) as u16).wrapping_sub(dx);
                self.spriteram[0][dst + 2] = ((ypos >> 8) as u16).wrapping_sub(dy);
                self.spriteram[0][dst + 3] = attributes;
            }
            src += 0x50 / 2;
        }
        self.need_process_spriteram = false;
    }

    fn sprite_process_enable_w(&mut self, enable: bool) {
        let old = self.sprite_process_enable;
        self.sprite_process_enable = enable;
        if !old && self.sprite_process_enable {
            self.spriteram_process();
        }
    }

    fn cpua_register_w(&mut self, data: u16, mask: u16) {
        let old = self.cpua_register;
        self.cpua_register = (self.cpua_register & !mask) | (data & mask);
        if self.cpua_register != old {
            let rising = (!old) & self.cpua_register;
            if (rising & 0x0008) != 0 {
                self.sound_irq_pending = true;
            }
            self.sprite_process_enable_w((self.cpua_register & 0x0040) == 0);
            if self.variant.has_sub_cpu() && (rising & 0x0010) != 0 {
                self.sub_irq_mask |= 1 << 6;
                self.sub_irq_dirty = true;
            }
        }
    }

    fn cpub_register_w(&mut self, data: u16, mask: u16) {
        let old = self.cpub_register;
        self.cpub_register = (self.cpub_register & !mask) | (data & mask);
        if self.cpub_register != old {
            let rising = (!old) & self.cpub_register;
            if (rising & 0x0001) != 0 {
                self.main_irq_mask |= 1 << 6;
                self.main_irq_dirty = true;
            }
            self.gfxrom_bank = ((self.cpub_register >> 2) & 1) as u8;
        }
    }

    fn gfx_bank_w(&mut self, data: u16, mask: u16) {
        if (mask & 0x00FF) != 0 {
            self.gfx_bank[0] = (data & 0x0F) as u8;
            self.gfx_bank[1] = ((data >> 4) & 0x0F) as u8;
        }
        if (mask & 0xFF00) != 0 {
            self.gfx_bank[2] = ((data >> 8) & 0x0F) as u8;
            self.gfx_bank[3] = ((data >> 12) & 0x0F) as u8;
        }
    }

    fn video_register_w(&mut self, reg: usize, data: u16, mask: u16) {
        let slot = match reg {
            0 => &mut self.video_register,
            1 => &mut self.scrollx[0],
            2 => &mut self.scrolly[0],
            3 => &mut self.scrollx[1],
            4 => &mut self.scrolly[1],
            5 => &mut self.scrollx[2],
            6 => &mut self.scrolly[2],
            _ => return,
        };
        *slot = (*slot & !mask) | (data & mask);
    }

    fn on_vblank(&mut self) {
        self.set_sprite_timer();
        if self.sprite_process_enable {
            if self.need_process_spriteram {
                self.spriteram_process();
            }
            self.need_process_spriteram = true;
            self.spriteram[1][0x1800..0x2000].copy_from_slice(&self.sprite_buffer[0..0x800]);
            self.sprite_buffer[0..0x800].copy_from_slice(&self.spriteram[0][0x1800..0x2000]);
        } else {
            let (s0, s1) = self.spriteram.split_at_mut(1);
            s1[0][0..0x2000].copy_from_slice(&s0[0][0..0x2000]);
        }

        if (self.cpua_register & 0x0020) != 0 {
            self.main_irq_mask |= 1 << 5;
            self.main_irq_dirty = true;
        }
        if self.variant.has_sub_cpu() && (self.cpub_register & 0x0002) != 0 {
            self.sub_irq_mask |= 1 << 5;
            self.sub_irq_dirty = true;
        }
    }

    #[inline]
    fn sprite_word(&self, addr: u32) -> u16 {
        if self.variant == Twin16Variant::Fround {
            let w = (addr & 0x7FFFF) as usize;
            return Self::read_be_u16(&self.gfxrom, w << 1);
        }
        match (addr >> 18) & 3 {
            0 | 1 => {
                let w = (addr & 0x7FFFF) as usize;
                Self::read_be_u16(&self.gfxrom, w << 1)
            }
            2 => {
                let hi = if (addr & (1 << 20)) != 0 { 0x40000 } else { 0 };
                let w = 0x80000 + (addr & 0x3FFFF) as usize + hi;
                Self::read_be_u16(&self.gfxrom, w << 1)
            }
            _ => {
                let w = (addr & 0xFFFF) as usize;
                Self::read_be_u16(&self.sprite_gfx_ram, w << 1)
            }
        }
    }

    #[inline]
    fn highest_ipl(mask: u8) -> u8 {
        if (mask & (1 << 6)) != 0 {
            6
        } else if (mask & (1 << 5)) != 0 {
            5
        } else {
            0
        }
    }
}

/// CPU A (Main MC68000) bus adapter.
struct Twin16MainBus<'a> {
    shared: &'a mut Twin16Shared,
}

impl M68kBus for Twin16MainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x03FFFF => self.shared.main_rom.get(a).copied().unwrap_or(0),
            0x040000..=0x043FFF => self.shared.comram[a - 0x040000],
            0x060000..=0x063FFF => self.shared.main_work_ram[a - 0x060000],
            0x080000..=0x080FFF => {
                if (a & 1) == 1 {
                    self.shared.palette.read_u8((a - 0x080000) >> 1)
                } else {
                    0
                }
            }
            0x0A0000..=0x0A0001 => {
                if (a & 1) == 1 {
                    self.shared.port_system
                } else {
                    0xFF
                }
            }
            0x0A0002..=0x0A0003 => {
                if (a & 1) == 1 {
                    self.shared.port_p1
                } else {
                    0xFF
                }
            }
            0x0A0004..=0x0A0005 => {
                if (a & 1) == 1 {
                    self.shared.port_p2
                } else {
                    0xFF
                }
            }
            0x0A0006..=0x0A0007 => {
                if (a & 1) == 1 {
                    self.shared.port_p3
                } else {
                    0xFF
                }
            }
            0x0A0010..=0x0A0011 => {
                if (a & 1) == 1 {
                    self.shared.dsw2
                } else {
                    0xFF
                }
            }
            0x0A0012..=0x0A0013 => {
                if (a & 1) == 1 {
                    self.shared.dsw1
                } else {
                    0xFF
                }
            }
            0x0A0018..=0x0A0019 => {
                if (a & 1) == 1 {
                    self.shared.dsw3
                } else {
                    0xFF
                }
            }
            0x0B0000..=0x0B03FF if self.shared.variant == Twin16Variant::Cuebrickj => {
                let bank = usize::from(self.shared.nvram_bank & 0x1F);
                self.shared.nvram[bank * 0x400 + (a - 0x0B0000)]
            }
            0x0C000E..=0x0C000F => {
                if (a & 1) == 1 {
                    self.shared.sprite_busy
                } else {
                    0
                }
            }
            0x100000..=0x103FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.fixram, a - 0x100000)
            }
            0x120000..=0x121FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.videoram[0], a - 0x120000)
            }
            0x122000..=0x123FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.videoram[1], a - 0x122000)
            }
            0x140000..=0x143FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.spriteram[0], a - 0x140000)
            }
            0x500000..=0x5FFFFF if self.shared.variant == Twin16Variant::Fround => {
                self.shared.tiles_rom.get(a - 0x500000).copied().unwrap_or(0)
            }
            0x600000..=0x6FFFFF if self.shared.variant == Twin16Variant::Fround => {
                self.shared.gfxrom.get(a - 0x600000).copied().unwrap_or(0)
            }
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x000000..=0x03FFFF => Twin16Shared::read_be_u16(&self.shared.main_rom, a),
            0x040000..=0x043FFF => Twin16Shared::read_be_u16(&self.shared.comram, a - 0x040000),
            0x060000..=0x063FFF => {
                Twin16Shared::read_be_u16(&self.shared.main_work_ram, a - 0x060000)
            }
            0x080000..=0x080FFF => u16::from(self.shared.palette.read_u8((a - 0x080000) >> 1)),
            0x0A0000 => 0xFF00 | u16::from(self.shared.port_system),
            0x0A0002 => 0xFF00 | u16::from(self.shared.port_p1),
            0x0A0004 => 0xFF00 | u16::from(self.shared.port_p2),
            0x0A0006 => 0xFF00 | u16::from(self.shared.port_p3),
            0x0A0010 => 0xFF00 | u16::from(self.shared.dsw2),
            0x0A0012 => 0xFF00 | u16::from(self.shared.dsw1),
            0x0A0018 => 0xFF00 | u16::from(self.shared.dsw3),
            0x0B0000..=0x0B03FF if self.shared.variant == Twin16Variant::Cuebrickj => {
                let bank = usize::from(self.shared.nvram_bank & 0x1F);
                Twin16Shared::read_be_u16(&self.shared.nvram, bank * 0x400 + (a - 0x0B0000))
            }
            0x0C000E => u16::from(self.shared.sprite_busy),
            0x100000..=0x103FFF => self.shared.fixram[(a - 0x100000) >> 1],
            0x120000..=0x121FFF => self.shared.videoram[0][(a - 0x120000) >> 1],
            0x122000..=0x123FFF => self.shared.videoram[1][(a - 0x122000) >> 1],
            0x140000..=0x143FFF => self.shared.spriteram[0][(a - 0x140000) >> 1],
            0x500000..=0x5FFFFF if self.shared.variant == Twin16Variant::Fround => {
                Twin16Shared::read_be_u16(&self.shared.tiles_rom, a - 0x500000)
            }
            0x600000..=0x6FFFFF if self.shared.variant == Twin16Variant::Fround => {
                Twin16Shared::read_be_u16(&self.shared.gfxrom, a - 0x600000)
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        let (data16, mask16) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        match a {
            0x040000..=0x043FFF => self.shared.comram[a - 0x040000] = val,
            0x060000..=0x063FFF => self.shared.main_work_ram[a - 0x060000] = val,
            0x080000..=0x080FFF => {
                if (a & 1) == 1 {
                    self.shared.palette.write_u8((a - 0x080000) >> 1, val);
                }
            }
            0x0A0000..=0x0A0001 => self.shared.cpua_register_w(data16, mask16),
            0x0A0009 => self.shared.sound_latch = val,
            0x0B0000..=0x0B03FF if self.shared.variant == Twin16Variant::Cuebrickj => {
                let bank = usize::from(self.shared.nvram_bank & 0x1F);
                self.shared.nvram[bank * 0x400 + (a - 0x0B0000)] = val;
            }
            0x0B0400 if self.shared.variant == Twin16Variant::Cuebrickj => {
                self.shared.nvram_bank = val & 0x1F;
            }
            0x0C0000..=0x0C000F => {
                self.shared.video_register_w((a - 0x0C0000) >> 1, data16, mask16);
            }
            0x0E0000..=0x0E0001 if self.shared.variant == Twin16Variant::Fround => {
                self.shared.gfx_bank_w(data16, mask16);
            }
            0x100000..=0x103FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.fixram, a - 0x100000, val);
            }
            0x120000..=0x121FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.videoram[0], a - 0x120000, val);
            }
            0x122000..=0x123FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.videoram[1], a - 0x122000, val);
            }
            0x140000..=0x143FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.spriteram[0], a - 0x140000, val);
            }
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x040000..=0x043FFF => {
                Twin16Shared::write_be_u16(&mut self.shared.comram, a - 0x040000, val)
            }
            0x060000..=0x063FFF => {
                Twin16Shared::write_be_u16(&mut self.shared.main_work_ram, a - 0x060000, val);
            }
            0x080000..=0x080FFF => {
                self.shared.palette.write_u8((a - 0x080000) >> 1, val as u8);
            }
            0x0A0000 => self.shared.cpua_register_w(val, 0xFFFF),
            0x0A0008 => self.shared.sound_latch = val as u8,
            0x0B0000..=0x0B03FF if self.shared.variant == Twin16Variant::Cuebrickj => {
                let bank = usize::from(self.shared.nvram_bank & 0x1F);
                Twin16Shared::write_be_u16(
                    &mut self.shared.nvram,
                    bank * 0x400 + (a - 0x0B0000),
                    val,
                );
            }
            0x0B0400 if self.shared.variant == Twin16Variant::Cuebrickj => {
                self.shared.nvram_bank = ((val >> 8) & 0x1F) as u8;
            }
            0x0C0000..=0x0C000F => {
                self.shared.video_register_w((a - 0x0C0000) >> 1, val, 0xFFFF);
            }
            0x0E0000 if self.shared.variant == Twin16Variant::Fround => {
                self.shared.gfx_bank_w(val, 0xFFFF);
            }
            0x100000..=0x103FFF => self.shared.fixram[(a - 0x100000) >> 1] = val,
            0x120000..=0x121FFF => self.shared.videoram[0][(a - 0x120000) >> 1] = val,
            0x122000..=0x123FFF => self.shared.videoram[1][(a - 0x122000) >> 1] = val,
            0x140000..=0x143FFF => self.shared.spriteram[0][(a - 0x140000) >> 1] = val,
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        Twin16Shared::highest_ipl(self.shared.main_irq_mask)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.shared.main_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.shared.main_irq_mask &= !(1 << level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// CPU B (Sub MC68000) bus adapter.
struct Twin16SubBus<'a> {
    shared: &'a mut Twin16Shared,
}

impl M68kBus for Twin16SubBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x03FFFF => self.shared.sub_rom.get(a).copied().unwrap_or(0),
            0x040000..=0x043FFF => self.shared.comram[a - 0x040000],
            0x060000..=0x063FFF => self.shared.sub_work_ram[a - 0x060000],
            0x080000..=0x09FFFF => self.shared.data_rom.get(a - 0x080000).copied().unwrap_or(0),
            0x400000..=0x403FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.spriteram[0], a - 0x400000)
            }
            0x480000..=0x481FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.videoram[0], a - 0x480000)
            }
            0x482000..=0x483FFF => {
                Twin16Shared::read_u16_ram_byte(&self.shared.videoram[1], a - 0x482000)
            }
            0x500000..=0x53FFFF => self.shared.zipram[a - 0x500000],
            0x600000..=0x6FFFFF => self.shared.gfxrom.get(a - 0x600000).copied().unwrap_or(0),
            0x700000..=0x77FFFF => {
                let bank_base = 0x100000 + usize::from(self.shared.gfxrom_bank & 1) * 0x80000;
                self.shared.gfxrom.get(bank_base + (a - 0x700000)).copied().unwrap_or(0)
            }
            0x780000..=0x79FFFF => self.shared.sprite_gfx_ram[a - 0x780000],
            _ => 0xFF,
        }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x000000..=0x03FFFF => Twin16Shared::read_be_u16(&self.shared.sub_rom, a),
            0x040000..=0x043FFF => Twin16Shared::read_be_u16(&self.shared.comram, a - 0x040000),
            0x060000..=0x063FFF => {
                Twin16Shared::read_be_u16(&self.shared.sub_work_ram, a - 0x060000)
            }
            0x080000..=0x09FFFF => Twin16Shared::read_be_u16(&self.shared.data_rom, a - 0x080000),
            0x400000..=0x403FFF => self.shared.spriteram[0][(a - 0x400000) >> 1],
            0x480000..=0x481FFF => self.shared.videoram[0][(a - 0x480000) >> 1],
            0x482000..=0x483FFF => self.shared.videoram[1][(a - 0x482000) >> 1],
            0x500000..=0x53FFFF => Twin16Shared::read_be_u16(&self.shared.zipram, a - 0x500000),
            0x600000..=0x6FFFFF => Twin16Shared::read_be_u16(&self.shared.gfxrom, a - 0x600000),
            0x700000..=0x77FFFF => {
                let bank_base = 0x100000 + usize::from(self.shared.gfxrom_bank & 1) * 0x80000;
                Twin16Shared::read_be_u16(&self.shared.gfxrom, bank_base + (a - 0x700000))
            }
            0x780000..=0x79FFFF => {
                Twin16Shared::read_be_u16(&self.shared.sprite_gfx_ram, a - 0x780000)
            }
            _ => 0xFFFF,
        }
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = (addr & 0x00FF_FFFF) as usize;
        let (data16, mask16) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        match a {
            0x040000..=0x043FFF => self.shared.comram[a - 0x040000] = val,
            0x060000..=0x063FFF => self.shared.sub_work_ram[a - 0x060000] = val,
            0x0A0000..=0x0A0001 => self.shared.cpub_register_w(data16, mask16),
            0x400000..=0x403FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.spriteram[0], a - 0x400000, val);
            }
            0x480000..=0x481FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.videoram[0], a - 0x480000, val);
            }
            0x482000..=0x483FFF => {
                Twin16Shared::write_u16_ram_byte(&mut self.shared.videoram[1], a - 0x482000, val);
            }
            0x500000..=0x53FFFF => self.shared.zipram[a - 0x500000] = val,
            0x780000..=0x79FFFF => self.shared.sprite_gfx_ram[a - 0x780000] = val,
            _ => {}
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x040000..=0x043FFF => {
                Twin16Shared::write_be_u16(&mut self.shared.comram, a - 0x040000, val)
            }
            0x060000..=0x063FFF => {
                Twin16Shared::write_be_u16(&mut self.shared.sub_work_ram, a - 0x060000, val);
            }
            0x0A0000 => self.shared.cpub_register_w(val, 0xFFFF),
            0x400000..=0x403FFF => self.shared.spriteram[0][(a - 0x400000) >> 1] = val,
            0x480000..=0x481FFF => self.shared.videoram[0][(a - 0x480000) >> 1] = val,
            0x482000..=0x483FFF => self.shared.videoram[1][(a - 0x482000) >> 1] = val,
            0x500000..=0x53FFFF => {
                Twin16Shared::write_be_u16(&mut self.shared.zipram, a - 0x500000, val)
            }
            0x780000..=0x79FFFF => {
                Twin16Shared::write_be_u16(&mut self.shared.sprite_gfx_ram, a - 0x780000, val);
            }
            _ => {}
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        Twin16Shared::highest_ipl(self.shared.sub_irq_mask)
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.shared.sub_irq_mask != 0 { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level < 8 {
            self.shared.sub_irq_mask &= !(1 << level);
        }
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }
}

/// Z80 sound subsystem state (YM2151 + K007232 + uPD7759C).
struct Twin16Audio {
    rom: Vec<u8>,
    ram: [u8; 0x800],
    k007232_rom: Vec<u8>,
    upd_rom: Vec<u8>,
    ym2151: Ym2151Runner,
    k007232: K007232Runner,
    upd7759: Upd7759Runner,
    last_sync_cycle: u64,
    render_audio: bool,
}

impl Twin16Audio {
    fn new(rom: Vec<u8>, k007232_rom: Vec<u8>, upd_rom: Vec<u8>) -> Self {
        let mut audio = Self {
            rom,
            ram: [0; 0x800],
            k007232_rom,
            upd_rom,
            ym2151: Ym2151Runner::new(SOUND_CHIP_CLOCK_HZ),
            k007232: K007232Runner::new(SOUND_CHIP_CLOCK_HZ),
            upd7759: Upd7759Runner::new(Upd7759Mode::Standalone, UPD7759_CLOCK_HZ),
            last_sync_cycle: 0,
            render_audio: true,
        };
        audio.reset(0);
        audio
    }

    fn reset(&mut self, z80_cycles: u64) {
        self.ram.fill(0);
        self.ym2151.reset();
        self.k007232.reset();
        self.upd7759.reset();
        // Matches MAME machine_reset(): reset_w(0) (in reset), start_w(1) (idle).
        self.upd7759.chip.set_reset(true);
        self.upd7759.chip.set_start(false, &self.upd_rom);
        self.last_sync_cycle = z80_cycles;
    }

    fn begin_frame(&mut self, render_audio: bool) {
        self.render_audio = render_audio;
        self.ym2151.begin_frame();
        self.k007232.begin_frame();
        self.upd7759.begin_frame();
    }

    fn sync_to(&mut self, at: u64) {
        if at <= self.last_sync_cycle {
            return;
        }
        let dt = (at - self.last_sync_cycle) as f64;
        self.last_sync_cycle = at;
        // Z80, YM2151, and K007232 all share the 3.579545 MHz clock.
        self.ym2151.advance(dt, self.render_audio);
        self.k007232.advance(dt, &self.k007232_rom, self.render_audio);
        self.upd7759.advance_seconds(dt / Z80_CLOCK_HZ, &self.upd_rom, self.render_audio);
    }
}

/// Z80 audio CPU bus adapter.
struct Twin16AudioBus<'a> {
    audio: &'a mut Twin16Audio,
    sound_latch: u8,
    irq_pending: &'a mut bool,
}

impl Z80Bus for Twin16AudioBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.audio.rom.get(usize::from(address)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.audio.ram[usize::from(address - 0x8000)],
            0xA000 => self.sound_latch,
            0xB000..=0xB00D => {
                self.audio.sync_to(at);
                let reg = (address - 0xB000) as u8;
                self.audio.k007232.chip.read(reg, Some(&self.audio.k007232_rom))
            }
            0xC000..=0xC001 => {
                self.audio.sync_to(at);
                self.audio.ym2151.chip.read_port((address & 1) as u8)
            }
            0xF000 => {
                self.audio.sync_to(at);
                // Active-low /BUSY pin: 0 while playing, 1 when idle.
                u8::from(!self.audio.upd7759.chip.busy())
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0x87FF => self.audio.ram[usize::from(address - 0x8000)] = value,
            0x9000 => {
                self.audio.sync_to(at);
                // Active-low /RESET on bit 1: 0 = reset, 1 = run.
                self.audio.upd7759.chip.set_reset((value & 0x02) == 0);
            }
            0xB000..=0xB00D => {
                self.audio.sync_to(at);
                let reg = (address - 0xB000) as u8;
                self.audio.k007232.chip.write(reg, value, Some(&self.audio.k007232_rom));
                if reg == 0x0C {
                    // Twin16 volume_callback: high nibble -> ch0, low nibble -> ch1, routed to both speakers.
                    let v0 = (value >> 4) & 0x0F;
                    let v1 = value & 0x0F;
                    self.audio.k007232.chip.set_volume(0, v0, v0);
                    self.audio.k007232.chip.set_volume(1, v1, v1);
                }
            }
            0xC000..=0xC001 => {
                self.audio.sync_to(at);
                self.audio.ym2151.chip.write_port((address & 1) as u8, value);
            }
            0xD000 => {
                self.audio.sync_to(at);
                self.audio.upd7759.chip.write_port(value);
            }
            0xE000 => {
                self.audio.sync_to(at);
                // Active-low /START inverted from bit 0: bit 0 = 1 triggers playback.
                self.audio.upd7759.chip.set_start((value & 0x01) != 0, &self.audio.upd_rom);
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

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if *self.irq_pending { at } else { u64::MAX }
    }

    fn acknowledge(&mut self, _at: u64) -> u8 {
        *self.irq_pending = false;
        0xFF
    }
}

/// Konami Twin16 arcade board driver.
struct Twin16Driver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sub_cpu: M68kCpu,
    audio_cpu: Z80Cpu,
    shared: Twin16Shared,
    audio: Twin16Audio,
    fixed_gfx: GfxBank,
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    main_cycle_accum: f64,
    sub_cycle_accum: f64,
    audio_cycle_accum: f64,
}

impl Twin16Driver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let variant = Twin16Variant::from_shortname(rom_set.desc.shortname);
        let main_rom = rom_set.require_region("maincpu")?.to_vec();
        let sub_rom = if variant.has_sub_cpu() {
            rom_set.require_region("sub")?.to_vec()
        } else {
            Vec::new()
        };
        let audio_rom = rom_set.require_region("audiocpu")?.to_vec();
        let fixed_rom = rom_set.require_region("fixed")?;
        let fixed_gfx = GfxBank::decode_packed_4bpp_8x8(fixed_rom);
        let gfxrom = rom_set.require_region("gfxrom")?.to_vec();
        let tiles_rom = if variant == Twin16Variant::Fround {
            rom_set.require_region("tiles")?.to_vec()
        } else {
            Vec::new()
        };
        let data_rom = rom_set.region("data").map(ToOwned::to_owned).unwrap_or_default();
        let k007232_rom = rom_set.require_region("k007232")?.to_vec();
        let upd_rom = rom_set.require_region("upd")?.to_vec();

        let sub_slices_per_line =
            if variant.has_sub_cpu() { DUAL_CPU_SUB_SLICES as u16 } else { 1 };
        let nvram_len = if variant == Twin16Variant::Cuebrickj { 0x8000 } else { 0 };

        let shared = Twin16Shared {
            variant,
            shortname: rom_set.desc.shortname,
            main_rom,
            sub_rom,
            data_rom,
            gfxrom,
            tiles_rom,
            comram: vec![0; 0x4000],
            main_work_ram: vec![0; 0x4000],
            sub_work_ram: vec![0; 0x4000],
            zipram: vec![0; if variant.has_sub_cpu() { 0x40000 } else { 0 }],
            sprite_gfx_ram: vec![0; if variant.has_sub_cpu() { 0x20000 } else { 0 }],
            nvram: vec![0; nvram_len],
            nvram_bank: 0,
            fixram: vec![0; 0x2000],
            videoram: [vec![0; 0x1000], vec![0; 0x1000]],
            spriteram: [vec![0; 0x2000], vec![0; 0x2000]],
            sprite_buffer: vec![0xFFFF; 0x800],
            palette: KonamiPalette::new(1024, KonamiPalFormat::Xbgr555Be),
            cpua_register: 0,
            cpub_register: 0,
            gfx_bank: [0; 4],
            gfxrom_bank: 0,
            video_register: 0,
            scrollx: [0; 3],
            scrolly: [0; 3],
            sprite_process_enable: true,
            sprite_busy: 0,
            sprite_busy_slices: 0,
            need_process_spriteram: false,
            sub_slices_per_line,
            main_irq_mask: 0,
            sub_irq_mask: 0,
            main_irq_dirty: false,
            sub_irq_dirty: false,
            sound_latch: 0,
            sound_irq_pending: false,
            port_system: 0xFF,
            port_p1: 0xFF,
            port_p2: 0xFF,
            port_p3: 0xFF,
            dsw1: 0xFF,
            dsw2: 0x5E,
            dsw3: 0xFF,
        };

        let surface =
            KonamiSurface::new(variant.screen_width(), 224, variant.screen_origin_x(), 16);
        let audio = Twin16Audio::new(audio_rom, k007232_rom, upd_rom);

        let mut driver = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: M68kCpu::new(),
            sub_cpu: M68kCpu::new(),
            audio_cpu: crate::z80::power_on(),
            shared,
            audio,
            fixed_gfx,
            surface,
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            main_cycle_accum: 0.0,
            sub_cycle_accum: 0.0,
            audio_cycle_accum: 0.0,
        };
        driver.update_dips(false);
        driver.reset();
        Ok(driver)
    }

    fn update_dips(&mut self, service_switch: bool) {
        let is_darkadv = self.shared.shortname == "darkadv";
        let mut dsw1 = 0xFFu8;
        if self.config.free_play && !is_darkadv {
            dsw1 &= 0xF0;
        }

        let mut dsw2 = match self.shared.shortname {
            "vulcan" | "vulcana" | "vulcanb" | "gradius2" | "gradius2a" | "gradius2b" => 0x5A,
            "cuebrickj" => 0x4B,
            _ => 0x5E,
        };
        let diff_bits = match self.config.difficulty {
            Difficulty::Default => dsw2 & 0x60,
            Difficulty::Easiest | Difficulty::Easy => 0x60,
            Difficulty::Normal => 0x40,
            Difficulty::Hard => 0x20,
            Difficulty::Hardest => 0x00,
        };
        dsw2 = (dsw2 & !0x60) | diff_bits;

        let mut dsw3 = match self.shared.shortname {
            "vulcan" | "vulcana" | "vulcanb" | "gradius2" | "gradius2a" | "gradius2b" => 0xFD,
            _ => 0xFF,
        };
        if service_switch {
            dsw3 &= !0x04;
        }

        self.shared.dsw1 = dsw1;
        self.shared.dsw2 = dsw2;
        self.shared.dsw3 = dsw3;
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = read_pad_with_stick(input, 0);
        let p2 = read_pad_with_stick(input, 1);
        let p3 = read_pad_with_stick(input, 2);
        let is_darkadv = self.shared.shortname == "darkadv";
        let is_devilw_family = self.shared.variant == Twin16Variant::Devilw;

        let mut sys = 0xFFu8;
        if p1.has(ArcadePad::COIN) {
            sys &= !0x01;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x02;
        }
        if is_darkadv && p3.has(ArcadePad::COIN) {
            sys &= !0x04;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x08;
        }
        if !is_devilw_family && p2.has(ArcadePad::START) {
            sys &= !0x10;
        }
        if p1.has(ArcadePad::SERVICE) {
            sys &= !0x40;
        }
        if is_darkadv && p2.has(ArcadePad::SERVICE) {
            sys &= !0x80;
        }

        self.shared.port_system = sys;
        let mut p1_byte = encode_konami8_player(p1);
        if is_darkadv && p3.has(ArcadePad::SERVICE) {
            p1_byte &= !0x80;
        }
        self.shared.port_p1 = p1_byte;
        self.shared.port_p2 = encode_konami8_player(p2);
        self.shared.port_p3 = if is_darkadv { encode_konami8_player(p3) } else { 0xFF };

        let service_sw = input.service_active || p1.has(ArcadePad::TEST);
        self.update_dips(service_sw);
    }

    fn draw_scroll_layer(
        &mut self,
        which: usize,
        opaque: bool,
        category_filter: Option<u8>,
        prio_or: u8,
    ) {
        let w = self.surface.width as usize;
        let h = self.surface.height as usize;
        let origin_x = self.surface.origin_x;
        let origin_y = self.surface.origin_y;
        let screen_flipx = (self.shared.video_register & TWIN16_SCREEN_FLIPX) != 0;
        let screen_flipy = (self.shared.video_register & TWIN16_SCREEN_FLIPY) != 0;
        let tile_flipy = (self.shared.video_register & TWIN16_TILE_FLIPY) != 0;
        let scroll_x = i32::from(self.shared.scrollx[1 + which]);
        let scroll_y = i32::from(self.shared.scrolly[1 + which]);
        let is_fround = self.shared.variant == Twin16Variant::Fround;
        let tile_data: &[u8] = if is_fround { &self.shared.tiles_rom } else { &self.shared.zipram };
        let tile_count = tile_data.len() / 32;
        if tile_count == 0 {
            return;
        }
        let tile_pow2 = tile_count.is_power_of_two();
        let tile_mask = tile_count - 1;
        let vram = &self.shared.videoram[which];
        let palette = &self.shared.palette;
        let gfx_bank = self.shared.gfx_bank;
        let update_prio = prio_or != 0;
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio = &mut self.surface.prio;

        for sy in 0..h {
            let vy = (sy as i32) + origin_y;
            let map_y = if screen_flipy { 255 - vy } else { vy };
            let py = (map_y.wrapping_add(scroll_y) & 511) as usize;
            let ty = py >> 3;
            let mut inner_y = py & 7;
            if tile_flipy {
                inner_y = 7 - inner_y;
            }
            let row_vram = ty << 6;
            let dst_row = sy * w;
            let dst_rgba = &mut fb_pixels[dst_row..dst_row + w];
            let dst_prio = &mut prio[dst_row..dst_row + w];

            let mut sx = 0usize;
            while sx < w {
                let vx = (sx as i32) + origin_x;
                let map_x = if screen_flipx { 319 - vx } else { vx };
                let px = (map_x.wrapping_add(scroll_x) & 511) as usize;
                let tx = px >> 3;
                let inner_x = px & 7;
                let span = if screen_flipx {
                    (inner_x + 1).min(w - sx)
                } else {
                    (8 - inner_x).min(w - sx)
                };

                let data = vram[row_vram | tx];
                if let Some(cat) = category_filter
                    && ((data >> 15) as u8) != cat
                {
                    sx += span;
                    continue;
                }

                let code = if is_fround {
                    let bank = usize::from((data >> 11) & 3);
                    (usize::from(gfx_bank[bank]) << 11) | usize::from(data & 0x7FF)
                } else {
                    usize::from(data & 0x1FFF)
                };
                let wrapped = if tile_pow2 { code & tile_mask } else { code % tile_count };
                let base = wrapped * 32 + inner_y * 4;
                let b0 = tile_data[base];
                let b1 = tile_data[base + 1];
                let b2 = tile_data[base + 2];
                let b3 = tile_data[base + 3];
                let pens = [
                    b0 >> 4,
                    b0 & 0x0F,
                    b1 >> 4,
                    b1 & 0x0F,
                    b2 >> 4,
                    b2 & 0x0F,
                    b3 >> 4,
                    b3 & 0x0F,
                ];

                let color = (which << 3) + usize::from(data >> 13);
                let pal_base = 0x200 + (color << 4);
                let out_rgba = &mut dst_rgba[sx..sx + span];
                let out_prio = &mut dst_prio[sx..sx + span];

                if let Some(pal16) = palette.bank16(pal_base) {
                    if !screen_flipx {
                        let src = &pens[inner_x..inner_x + span];
                        if opaque {
                            if update_prio {
                                for k in 0..span {
                                    out_rgba[k] = pal16[usize::from(src[k])];
                                    out_prio[k] |= prio_or;
                                }
                            } else {
                                for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                    *dst = pal16[usize::from(pen)];
                                }
                            }
                        } else if update_prio {
                            for k in 0..span {
                                let pen = src[k];
                                if pen != 0 {
                                    out_rgba[k] = pal16[usize::from(pen)];
                                    out_prio[k] |= prio_or;
                                }
                            }
                        } else {
                            for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                                if pen != 0 {
                                    *dst = pal16[usize::from(pen)];
                                }
                            }
                        }
                    } else if opaque {
                        for k in 0..span {
                            let pen = pens[inner_x - k];
                            out_rgba[k] = pal16[usize::from(pen)];
                            if update_prio {
                                out_prio[k] |= prio_or;
                            }
                        }
                    } else {
                        for k in 0..span {
                            let pen = pens[inner_x - k];
                            if pen != 0 {
                                out_rgba[k] = pal16[usize::from(pen)];
                                if update_prio {
                                    out_prio[k] |= prio_or;
                                }
                            }
                        }
                    }
                } else {
                    for k in 0..span {
                        let pen = if !screen_flipx { pens[inner_x + k] } else { pens[inner_x - k] };
                        if pen != 0 || opaque {
                            out_rgba[k] = palette.get(pal_base + usize::from(pen));
                            if update_prio {
                                out_prio[k] |= prio_or;
                            }
                        }
                    }
                }
                sx += span;
            }
        }
    }

    fn draw_sprites(&mut self) {
        let w = self.surface.width as i32;
        let h = self.surface.height as i32;
        let origin_x = self.surface.origin_x;
        let origin_y = self.surface.origin_y;
        let clip_min_x = origin_x;
        let clip_max_x = origin_x + w - 1;
        let clip_min_y = origin_y;
        let clip_max_y = origin_y + h - 1;
        let screen_flipx = (self.shared.video_register & TWIN16_SCREEN_FLIPX) != 0;
        let screen_flipy = (self.shared.video_register & TWIN16_SCREEN_FLIPY) != 0;
        let stride = self.surface.width as usize;

        let shared = &self.shared;
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();
        let prio = &mut self.surface.prio;

        let mut src = 0x2000usize;
        while src > 0x1800 {
            src -= 4;
            let attributes = shared.spriteram[1][src + 3];
            let mut code = shared.spriteram[1][src];
            if code == 0xFFFF || (attributes & 0x8000) == 0 {
                continue;
            }

            let mut xpos = i32::from(shared.spriteram[1][src + 1]);
            let mut ypos = i32::from(shared.spriteram[1][src + 2]);
            let pal_base = 0x100 + (usize::from(attributes & 0x0F) << 4);
            let height = 16i32 << ((attributes >> 6) & 3);
            let width = 16i32 << ((attributes >> 4) & 3);
            let mut flipy = (attributes & 0x0200) != 0;
            let mut flipx = (attributes & 0x0100) != 0;

            if (height & width) == 64 {
                code &= !8;
            } else if (height & width) == 32 {
                code &= !3;
            } else if (height | width) == 48 {
                code &= !1;
            }

            let mut pen_addr = u32::from(code) << 6;

            if screen_flipy {
                if ypos > 65000 {
                    ypos -= 65536;
                }
                ypos = 256 - ypos - height;
                flipy = !flipy;
            }
            if screen_flipx {
                if xpos > 65000 {
                    xpos -= 65536;
                }
                xpos = 320 - xpos - width;
                flipx = !flipx;
            }
            if xpos >= 320 {
                xpos -= 65536;
            }
            if ypos >= 256 {
                ypos -= 65536;
            }

            // Early horizontal reject.
            if xpos + width - 1 < clip_min_x || xpos > clip_max_x {
                continue;
            }

            // Early vertical clip to visible rows.
            let (row0, row1) = if !flipy {
                ((clip_min_y - ypos).clamp(0, height), (clip_max_y + 1 - ypos).clamp(0, height))
            } else {
                (
                    (ypos + height - 1 - clip_max_y).clamp(0, height),
                    (ypos + height - clip_min_y).clamp(0, height),
                )
            };
            if row0 >= row1 {
                continue;
            }

            let sx_start = if flipx { xpos + width - 1 } else { xpos };
            let sy_start = if flipy { ypos + height - 1 } else { ypos };
            let xinc = if flipx { -1 } else { 1 };
            let yinc = if flipy { -1 } else { 1 };
            let pitch = (width >> 2) as u32;
            let words_per_row = (width >> 2) as usize;
            let fully_inside_x = xpos >= clip_min_x && xpos + width - 1 <= clip_max_x;
            let pal16 = shared.palette.bank16(pal_base);

            let mut sy = sy_start + row0 * yinc;
            pen_addr = pen_addr.wrapping_add((row0 as u32).wrapping_mul(pitch));

            for _ in row0..row1 {
                let row_idx = ((sy - origin_y) as usize) * stride;
                let mut sx = sx_start;
                let mut pen_addr_x = pen_addr;

                if fully_inside_x {
                    for _ in 0..words_per_row {
                        let mut pen_word = shared.sprite_word(pen_addr_x);
                        pen_addr_x = pen_addr_x.wrapping_add(1);
                        if pen_word == 0 {
                            sx += xinc * 4;
                            continue;
                        }
                        for _ in 0..4 {
                            let pixel = (pen_word >> 12) & 0x0F;
                            if pixel != 0 {
                                let idx = row_idx + ((sx - origin_x) as usize);
                                let pr = prio[idx];
                                if (pr & TWIN16_SPRITE_OCCUPIED) == 0 {
                                    prio[idx] = pr | TWIN16_SPRITE_OCCUPIED;
                                    if pixel == 0x0F {
                                        if (pr & TWIN16_BG_NO_SHADOW) == 0 {
                                            // 40% brightness shadow factor (matches twin16.cpp).
                                            let px = &mut fb_pixels[idx];
                                            px[0] = ((u16::from(px[0]) * 102) >> 8) as u8;
                                            px[1] = ((u16::from(px[1]) * 102) >> 8) as u8;
                                            px[2] = ((u16::from(px[2]) * 102) >> 8) as u8;
                                        }
                                    } else if (pr & TWIN16_BG_OVER_SPRITES) == 0 {
                                        fb_pixels[idx] = if let Some(p16) = pal16 {
                                            p16[usize::from(pixel)]
                                        } else {
                                            shared.palette.get(pal_base + usize::from(pixel))
                                        };
                                    }
                                }
                            }
                            sx += xinc;
                            pen_word <<= 4;
                        }
                    }
                } else {
                    for _ in 0..words_per_row {
                        let mut pen_word = shared.sprite_word(pen_addr_x);
                        pen_addr_x = pen_addr_x.wrapping_add(1);
                        if pen_word == 0 {
                            sx += xinc * 4;
                            continue;
                        }
                        for _ in 0..4 {
                            let pixel = (pen_word >> 12) & 0x0F;
                            if pixel != 0 && (clip_min_x..=clip_max_x).contains(&sx) {
                                let idx = row_idx + ((sx - origin_x) as usize);
                                let pr = prio[idx];
                                if (pr & TWIN16_SPRITE_OCCUPIED) == 0 {
                                    prio[idx] = pr | TWIN16_SPRITE_OCCUPIED;
                                    if pixel == 0x0F {
                                        if (pr & TWIN16_BG_NO_SHADOW) == 0 {
                                            // 40% brightness shadow factor (matches twin16.cpp).
                                            let px = &mut fb_pixels[idx];
                                            px[0] = ((u16::from(px[0]) * 102) >> 8) as u8;
                                            px[1] = ((u16::from(px[1]) * 102) >> 8) as u8;
                                            px[2] = ((u16::from(px[2]) * 102) >> 8) as u8;
                                        }
                                    } else if (pr & TWIN16_BG_OVER_SPRITES) == 0 {
                                        fb_pixels[idx] = if let Some(p16) = pal16 {
                                            p16[usize::from(pixel)]
                                        } else {
                                            shared.palette.get(pal_base + usize::from(pixel))
                                        };
                                    }
                                }
                            }
                            sx += xinc;
                            pen_word <<= 4;
                        }
                    }
                }
                sy += yinc;
                pen_addr = pen_addr.wrapping_add(pitch);
            }
        }
    }

    fn draw_fixed_layer(&mut self) {
        let w = self.surface.width as usize;
        let h = self.surface.height as usize;
        let origin_x = self.surface.origin_x;
        let origin_y = self.surface.origin_y;
        let screen_flipx = (self.shared.video_register & TWIN16_SCREEN_FLIPX) != 0;
        let screen_flipy = (self.shared.video_register & TWIN16_SCREEN_FLIPY) != 0;
        let fixram = &self.shared.fixram;
        let palette = &self.shared.palette;
        let fixed_gfx = &self.fixed_gfx;
        let (fb_pixels, _) = self.surface.fb.rgba_mut().as_chunks_mut::<4>();

        for sy in 0..h {
            let vy = (sy as i32) + origin_y;
            let map_y = (if screen_flipy { 255 - vy } else { vy } & 255) as usize;
            let ty = map_y >> 3;
            let fine_y = map_y & 7;
            let row_fix = ty << 6;
            let dst_row = sy * w;
            let dst_rgba = &mut fb_pixels[dst_row..dst_row + w];

            let mut sx = 0usize;
            while sx < w {
                let vx = (sx as i32) + origin_x;
                let map_x = (if screen_flipx { 319 - vx } else { vx } & 511) as usize;
                let tx = map_x >> 3;
                let fine_x = map_x & 7;
                let span =
                    if screen_flipx { (fine_x + 1).min(w - sx) } else { (8 - fine_x).min(w - sx) };

                let attr = fixram[row_fix | tx];
                let code = usize::from(attr & 0x1FF);
                let tile = fixed_gfx.tile(code);
                if tile.len() < 64 {
                    sx += span;
                    continue;
                }
                let flip_tile_x = (attr & 0x2000) != 0;
                let inner_y = if (attr & 0x4000) != 0 { 7 - fine_y } else { fine_y };
                let tile_line = &tile[inner_y * 8..inner_y * 8 + 8];
                let start_px = if flip_tile_x { 7 - fine_x } else { fine_x };
                let step_forward = screen_flipx == flip_tile_x;
                let color = usize::from((attr >> 9) & 0x0F);
                let pal_base = color << 4;
                let out_rgba = &mut dst_rgba[sx..sx + span];

                if let Some(pal16) = palette.bank16(pal_base) {
                    if step_forward {
                        let src = &tile_line[start_px..start_px + span];
                        for (dst, &pen) in out_rgba.iter_mut().zip(src) {
                            if pen != 0 {
                                *dst = pal16[usize::from(pen) & 0x0F];
                            }
                        }
                    } else {
                        for k in 0..span {
                            let pen = tile_line[start_px - k];
                            if pen != 0 {
                                out_rgba[k] = pal16[usize::from(pen) & 0x0F];
                            }
                        }
                    }
                } else {
                    for (k, dst_px) in out_rgba.iter_mut().enumerate().take(span) {
                        let px = if step_forward { start_px + k } else { start_px - k };
                        let pen = tile_line[px];
                        if pen != 0 {
                            *dst_px = palette.get(pal_base + usize::from(pen));
                        }
                    }
                }
                sx += span;
            }
        }
    }

    fn render_video(&mut self) {
        self.surface.clear([0, 0, 0, 0xFF]);

        match (self.shared.video_register >> 2) & 3 {
            0 => {
                self.draw_scroll_layer(1, true, None, 0);
                self.draw_scroll_layer(0, false, None, 0);
            }
            1 => {
                self.draw_scroll_layer(1, true, None, 0);
                self.draw_scroll_layer(0, false, None, TWIN16_BG_OVER_SPRITES);
            }
            2 => {
                self.draw_scroll_layer(0, true, None, 0);
                self.draw_scroll_layer(0, false, None, TWIN16_BG_NO_SHADOW);
                self.draw_scroll_layer(1, false, None, 0);
            }
            _ => {
                self.draw_scroll_layer(0, true, None, 0);
                self.draw_scroll_layer(1, false, Some(0), 0);
                self.draw_scroll_layer(
                    1,
                    false,
                    Some(1),
                    TWIN16_BG_OVER_SPRITES | TWIN16_BG_NO_SHADOW,
                );
            }
        }

        self.draw_sprites();
        self.draw_fixed_layer();
    }
}

/// Encodes standard Konami 8-bit active-low player controls (`LEFT, RIGHT, UP, DOWN, B1, B2, B3`).
#[inline]
fn encode_konami8_player(pad: ArcadePad) -> u8 {
    let mut b = 0xFFu8;
    if pad.has(ArcadePad::LEFT) {
        b &= !0x01;
    }
    if pad.has(ArcadePad::RIGHT) {
        b &= !0x02;
    }
    if pad.has(ArcadePad::UP) {
        b &= !0x04;
    }
    if pad.has(ArcadePad::DOWN) {
        b &= !0x08;
    }
    if pad.has(ArcadePad::BTN1) {
        b &= !0x10;
    }
    if pad.has(ArcadePad::BTN2) {
        b &= !0x20;
    }
    if pad.has(ArcadePad::BTN3) {
        b &= !0x40;
    }
    b
}

impl ArcadeDriver for Twin16Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.shared.variant.has_sub_cpu() {
            format!(
                "Konami Twin16: 2x MC68000 @ 9.216 MHz + Z80 @ 3.58 MHz + YM2151 + K007232 + uPD7759 ({}x224)",
                self.surface.width
            )
        } else {
            "Konami Twin16 (Final Round): MC68000 @ 9.216 MHz + Z80 @ 3.58 MHz + YM2151 + K007232 + uPD7759 (320x224)".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        self.audio.begin_frame(render_audio);
        let audio_frames = frame_audio_samples(DEFAULT_SAMPLE_RATE, REFRESH_HZ);
        if render_audio {
            self.mixer.begin_frame(audio_frames);
        }

        let has_sub = self.shared.variant.has_sub_cpu();
        let sub_slices = usize::from(self.shared.sub_slices_per_line);
        let total_slices = VTOTAL * sub_slices;

        let main_frame_cycles = scale_cycles(
            (M68K_CLOCK_HZ / REFRESH_HZ).round() as u64,
            self.config.cpu_speed_percent,
        ) as f64;
        let sub_frame_cycles = main_frame_cycles;
        let audio_frame_cycles = Z80_CLOCK_HZ / REFRESH_HZ;

        let main_per_slice = main_frame_cycles / (total_slices as f64);
        let sub_per_slice = sub_frame_cycles / (total_slices as f64);
        let audio_per_line = audio_frame_cycles / (VTOTAL as f64);

        for scanline in 0..VTOTAL {
            if scanline == VBLANK_SCANLINE {
                self.shared.on_vblank();
                if self.shared.main_irq_dirty {
                    self.shared.main_irq_dirty = false;
                    self.main_cpu.invalidate_irq_cache();
                }
                if has_sub && self.shared.sub_irq_dirty {
                    self.shared.sub_irq_dirty = false;
                    self.sub_cpu.invalidate_irq_cache();
                }
            }

            for _ in 0..sub_slices {
                self.shared.tick_sprite_timer();

                // Run CPU A (Main 68000)
                self.main_cycle_accum += main_per_slice;
                let main_step = self.main_cycle_accum.floor() as u64;
                if main_step > 0 {
                    self.main_cycle_accum -= main_step as f64;
                    let target = self.main_cpu.cycles().wrapping_add(main_step);
                    let mut bus = Twin16MainBus { shared: &mut self.shared };
                    self.main_cpu.run(&mut bus, target);
                    if has_sub && self.shared.sub_irq_dirty {
                        self.shared.sub_irq_dirty = false;
                        self.sub_cpu.invalidate_irq_cache();
                    }
                }

                // Run CPU B (Sub 68000)
                if has_sub {
                    self.sub_cycle_accum += sub_per_slice;
                    let sub_step = self.sub_cycle_accum.floor() as u64;
                    if sub_step > 0 {
                        self.sub_cycle_accum -= sub_step as f64;
                        let target = self.sub_cpu.cycles().wrapping_add(sub_step);
                        let mut bus = Twin16SubBus { shared: &mut self.shared };
                        self.sub_cpu.run(&mut bus, target);
                        if self.shared.main_irq_dirty {
                            self.shared.main_irq_dirty = false;
                            self.main_cpu.invalidate_irq_cache();
                        }
                    }
                }
            }

            // Run Z80 sound CPU once per scanline with cycle-exact audio chip catch-up
            self.audio_cycle_accum += audio_per_line;
            let audio_step = self.audio_cycle_accum.floor() as u64;
            if audio_step > 0 {
                self.audio_cycle_accum -= audio_step as f64;
                let target = self.audio_cpu.cycles().wrapping_add(audio_step);
                let latch = self.shared.sound_latch;
                let mut bus = Twin16AudioBus {
                    audio: &mut self.audio,
                    sound_latch: latch,
                    irq_pending: &mut self.shared.sound_irq_pending,
                };
                self.audio_cpu.run(&mut bus, target);
                self.audio.sync_to(self.audio_cpu.cycles());
            }
        }

        if render_video {
            self.render_video();
        }

        if render_audio {
            self.audio.ym2151.mix_into(&mut self.mixer, route(1.0, YM2151));
            self.audio.k007232.mix_sum_into(&mut self.mixer, route(0.12, K007232));
            self.audio.upd7759.mix_into(&mut self.mixer, route(0.20, UPD7759));
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
    }

    fn reset(&mut self) {
        self.shared.reset();
        {
            let mut bus = Twin16MainBus { shared: &mut self.shared };
            self.main_cpu.reset(&mut bus);
        }
        if self.shared.variant.has_sub_cpu() {
            let mut bus = Twin16SubBus { shared: &mut self.shared };
            self.sub_cpu.reset(&mut bus);
        }
        self.audio_cpu.reset();
        self.audio.reset(self.audio_cpu.cycles());
        self.mixer.reset();
        self.audio_out.clear();
        self.main_cycle_accum = 0.0;
        self.sub_cycle_accum = 0.0;
        self.audio_cycle_accum = 0.0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let service_sw = (self.shared.dsw3 & 0x04) == 0;
        self.update_dips(service_sw);
    }

    fn fast_boot_frames(&self) -> usize {
        960
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TW16", 1, |io, _| {
            self.main_cpu.state(io);
            if self.shared.variant.has_sub_cpu() {
                self.sub_cpu.state(io);
            }
            self.audio_cpu.state(io);

            io.bytes(&mut self.shared.comram);
            io.bytes(&mut self.shared.main_work_ram);
            io.bytes(&mut self.shared.sub_work_ram);
            io.bytes(&mut self.shared.zipram);
            io.bytes(&mut self.shared.sprite_gfx_ram);
            io.bytes(&mut self.shared.nvram);
            self.shared.nvram_bank.state(io);

            state_u16_slice(io, &mut self.shared.fixram);
            state_u16_slice(io, &mut self.shared.videoram[0]);
            state_u16_slice(io, &mut self.shared.videoram[1]);
            state_u16_slice(io, &mut self.shared.spriteram[0]);
            state_u16_slice(io, &mut self.shared.spriteram[1]);
            state_u16_slice(io, &mut self.shared.sprite_buffer);
            self.shared.palette.state(io);

            self.shared.cpua_register.state(io);
            self.shared.cpub_register.state(io);
            io.bytes(&mut self.shared.gfx_bank);
            self.shared.gfxrom_bank.state(io);
            self.shared.video_register.state(io);
            state_u16_slice(io, &mut self.shared.scrollx);
            state_u16_slice(io, &mut self.shared.scrolly);
            self.shared.sprite_process_enable.state(io);
            self.shared.sprite_busy.state(io);
            self.shared.sprite_busy_slices.state(io);
            self.shared.need_process_spriteram.state(io);

            self.shared.main_irq_mask.state(io);
            self.shared.sub_irq_mask.state(io);
            self.shared.sound_latch.state(io);
            self.shared.sound_irq_pending.state(io);

            io.bytes(&mut self.audio.ram);
            self.audio.ym2151.state(io);
            self.audio.k007232.state(io);
            self.audio.upd7759.state(io);
            self.audio.last_sync_cycle.state(io);

            self.mixer.state(io);
            self.main_cycle_accum.state(io);
            self.sub_cycle_accum.state(io);
            self.audio_cycle_accum.state(io);

            if io.loading() {
                self.main_cpu.invalidate_irq_cache();
                if self.shared.variant.has_sub_cpu() {
                    self.sub_cpu.invalidate_irq_cache();
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.shared.variant == Twin16Variant::Cuebrickj {
            Some(&self.shared.nvram)
        } else {
            None
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if self.shared.variant == Twin16Variant::Cuebrickj {
            let n = data.len().min(self.shared.nvram.len());
            self.shared.nvram[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.shared.main_work_ram)
    }
}

/// Constructs a Konami Twin16 arcade board driver instance.
///
/// # Errors
/// Returns an error if any required ROM region is missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Twin16Driver::new(rom_set, config)?))
}
