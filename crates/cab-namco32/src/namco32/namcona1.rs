//! Namco NA-1 / NA-2 (`namcona1`) arcade board driver.
//!
//! Hardware architecture:
//! - Main CPU: Motorola MC68000 @ `12.52825 MHz` (`50.113 MHz / 4`)
//! - Sound / I/O MCU: Mitsubishi M37710 (`C69` on NA-1, `C70` on NA-2) @ `12.52825 MHz`,
//!   running the optional internal 16 KiB ROM when present OR a clean-room built-in C69/C70
//!   mailbox/input/sound HLE fallback so zero external MCU BIOS archives are required
//! - Audio: Namco C219 (ASIC219) 16-channel stereo PCM synthesizer @ `44.1 kHz` sampling
//!   directly out of the 512 KiB shared work RAM
//! - Video: Namco C218 + C215 custom video system (`304x224 @ 60 Hz`, 4 scrolling 64x64
//!   tilemaps with per-scanline scroll/line-select + 1 ROZ layer + 256 multi-tile 4bpp/8bpp
//!   sprites with 1bpp shape mask + DMA blitter + 4096-entry 15-bit/dual-8-bit palette)
//! - Storage: Parallel 28C16 (2 KiB) or 28C64 (8 KiB on `xday2`) EEPROM
//! - Protection: Per-game custom key ASIC (`C348`..`C394`)
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/namcona1.h` / `namcona1.cpp` / `namcona1_v.cpp`
//! - `src/mame/namco/namcomcu.cpp`

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m37710::{Bus as M377Bus, IrqSource, M37710, Variant as M377Variant};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_namco_c140::{NamcoC140, Variant as C140Variant};
use forge_state::{StateIo, Stateful};

use super::namcona1_roms::REFRESH_HZ;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame, frame, m68k};

/// Board driver identifier for Namco NA-1 / NA-2.
pub const DRIVER_ID: &str = "namcona1";

const SCREEN_W: usize = 304;
const SCREEN_H: usize = 224;
const SCREEN_PIXELS: usize = SCREEN_W * SCREEN_H;
const VIS_Y_START: i32 = 32;
const TOTAL_SCANLINES: usize = 256;

const MASTER_CLOCK_HZ: u64 = 50_113_000;
const CPU_CLOCK_HZ: u64 = MASTER_CLOCK_HZ / 4; // 12,528,250 Hz
const CYCLES_PER_FRAME: u64 = CPU_CLOCK_HZ / 60; // 208,804

/// Per-game NA-1 / NA-2 KeyCus identity and board variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Na1GameType {
    /// Bakuretsu Quiz Ma-Q Dai Bouken (`C348`).
    Bkrtmaq,
    /// Fighter & Attacker / F/A (`C349`).
    Fa,
    /// Exvania (`C350`).
    Exvania,
    /// Cosmo Gang the Puzzle (`C356`).
    Cgangpzl,
    /// Super World Court (`C357`).
    Swcourt,
    /// Super World Court bootleg.
    Swcourtb,
    /// Emeraldia (`C358`).
    Emeralda,
    /// Numan Athletics (`C359`).
    Numanath,
    /// Knuckle Heads (`C360`).
    Knckhead,
    /// Nettou! Gekitou! Quiztou!! (`C365`).
    Quiztou,
    /// Tinkle Pit (`C367`).
    Tinklpit,
    /// X-Day 2 (`C394`, 8 KiB EEPROM + printer/RTC stubs).
    Xday2,
    /// Zelos / Bin Bin Bingo (no KeyCus).
    Zelos,
}

impl Na1GameType {
    /// Resolves the hardware profile for a ROM set shortname.
    #[must_use]
    pub fn from_shortname(name: &str) -> Self {
        match name {
            "bkrtmaq" => Self::Bkrtmaq,
            "fghtatck" | "fa" => Self::Fa,
            "exvania" | "exvaniaj" => Self::Exvania,
            "cgangpzl" | "cgangpzlj" => Self::Cgangpzl,
            "swcourt" | "swcourtj" => Self::Swcourt,
            "swcourtb" => Self::Swcourtb,
            "emeralda" | "emeraldaj" | "emeraldajb" | "emeraldajd" => Self::Emeralda,
            "numanath" | "numanathj" => Self::Numanath,
            "knckhead" | "knckheadj" | "knckheadjp" => Self::Knckhead,
            "quiztou" => Self::Quiztou,
            "tinklpit" => Self::Tinklpit,
            "xday2" => Self::Xday2,
            _ => Self::Zelos,
        }
    }

    const fn is_quiz(self) -> bool {
        matches!(self, Self::Bkrtmaq | Self::Quiztou)
    }
}

/// Evaluates the Tinkle Pit (`C367`) 32-bit LFSR key swap formula.
#[must_use]
pub fn tinklpit_key_step(keyval: &mut u32) -> u16 {
    let v = *keyval;
    let bit = |b: u32| ((v >> b) & 1) as u16;
    let res = (bit(22) << 15)
        | (bit(26) << 14)
        | (bit(31) << 13)
        | (bit(23) << 12)
        | (bit(18) << 11)
        | (bit(20) << 10)
        | (bit(16) << 9)
        | (bit(30) << 8)
        | (bit(24) << 7)
        | (bit(21) << 6)
        | (bit(25) << 5)
        | (bit(19) << 4)
        | (bit(17) << 3)
        | (bit(29) << 2)
        | (bit(28) << 1)
        | bit(27);

    *keyval >>= 1;
    if *keyval == 0 || ((*keyval & 0x5800_0C00).count_ones() & 1) != 0 {
        *keyval ^= 0x8000_0000;
    }
    res
}

/// 5-bit to 8-bit color expansion (`pal5bit`).
#[inline]
const fn pal5bit(v: u16) -> u8 {
    let c = (v & 0x1F) as u8;
    (c << 3) | (c >> 2)
}

/// Evaluates the NA-1 custom key chip read at word `offset` (`0..8`).
#[must_use]
pub fn read_custom_key(
    game: Na1GameType,
    offset: usize,
    rng: &mut u32,
    count: &mut u16,
    keyval: &mut u32,
) -> u16 {
    let next_rand = |s: &mut u32| -> u16 {
        let mut x = if *s == 0 { 0xA5A5_1234 } else { *s };
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        *s = x;
        (x & 0xFFFF) as u16
    };
    let old = *count;
    loop {
        *count = next_rand(rng);
        if *count != old {
            break;
        }
    }

    match game {
        Na1GameType::Bkrtmaq if offset == 2 => 0x015C,
        Na1GameType::Fa => match offset {
            2 => 0x015D,
            4 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Exvania if offset == 2 => 0x015E,
        Na1GameType::Cgangpzl => match offset {
            1 => 0x0164,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Swcourt => match offset {
            1 => 0x0165,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Emeralda => match offset {
            1 => 0x0166,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Numanath => match offset {
            1 => 0x0167,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Knckhead => match offset {
            1 => 0x0168,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Quiztou if offset == 2 => 0x016D,
        Na1GameType::Tinklpit => match offset {
            7 => 0x016F,
            4 => {
                *keyval = 0;
                next_rand(rng)
            }
            3 => tinklpit_key_step(keyval),
            _ => next_rand(rng),
        },
        Na1GameType::Xday2 => match offset {
            2 => 0x018A,
            3 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Swcourtb => match offset {
            1 => 0x8061,
            2 => *count,
            _ => next_rand(rng),
        },
        Na1GameType::Zelos => 0,
        _ => next_rand(rng),
    }
}

struct Na1State {
    game: Na1GameType,
    prgrom: Vec<u8>,
    maskrom: Vec<u8>,
    mcu_rom: Vec<u8>,
    has_mcu_rom: bool,
    /// 512 KiB shared work RAM (big-endian bytes for 68000 and C219).
    workram: Vec<u8>,
    /// 32 KiB private M37710 MCU RAM (`0x003000..=0x00AFFF`).
    mcu_ram: Vec<u8>,
    /// Parallel 28C16 (2 KiB) or 28C64 (8 KiB on `xday2`) EEPROM.
    eeprom: Vec<u8>,
    /// Video registers (`0xEFFF00..=0xEFFFFF`, 128 words).
    vreg: [u16; 0x80],
    /// Palette RAM (`0xF00000..=0xF01FFF`, 4096 words).
    paletteram: Vec<u16>,
    /// Cached RGBA8888 palette: `0..0x1000` normal, `0x1000..0x2000` alt 8-bit, `0x2000..0x3000` shadow.
    palette_rgba: Vec<[u8; 4]>,
    palette_dirty: bool,
    /// 256 KiB character/sprite pixel RAM (`0xF40000..=0xF7FFFF`).
    cgram: Vec<u8>,
    /// 32 KiB 1bpp shape/transparency mask RAM (4096 tiles x 8 bytes).
    shaperam: Vec<u8>,
    /// 48 KiB tilemap VRAM (`0xFF0000..=0xFFBFFF`, `0x6000` words).
    videoram: Vec<u16>,
    /// 8 KiB extra video scratch RAM (`0xFFC000..=0xFFDFFF`).
    extra_vram: Vec<u8>,
    /// 4 KiB line scroll RAM (`0xFFE000..=0xFFEFFF`, `0x800` words).
    scroll: Vec<u16>,
    /// 4 KiB sprite RAM (`0xFFF000..=0xFFFFFF`, `0x800` words).
    spriteram: Vec<u16>,
    /// 8-word MCU communications mailbox (`0x3F8000..=0x3FFFFF`).
    mailbox: [u16; 8],
    /// Pending M37710 INT0 request from 68000 mailbox write.
    mcu_irq0_pending: bool,
    /// M37710 parallel port latches (`P4`, `P5`, `P6`, `P8`).
    mcu_port4: u8,
    mcu_port5: u8,
    mcu_port6: u8,
    mcu_port8: u8,
    /// True once C69/C70 (or HLE boot) releases the 68000 from reset.
    m68k_released: bool,
    m68k_release_edge: bool,
    /// Interrupt enable latch (set on first write to `vreg[0x1A/2]`).
    enable_interrupts: bool,
    /// Pending 68000 IPL lines (bit 3 = POSIRQ, bit 4 = VBLANK).
    m68k_irq_mask: u8,
    /// KeyCus deterministic state.
    rng_state: u32,
    key_count: u16,
    key_val: u32,
    /// Muxed input bytes `[P4, DSW, P1, P2]` and `P3` (all active-low).
    inputs_mux: [u8; 4],
    input_p3: u8,
    /// Namco C219 16-channel PCM synthesizer.
    c219: NamcoC140,
    /// Zelos auxiliary control latch.
    zelos_ctrl: u16,
}

impl Na1State {
    fn update_palette_entry(&mut self, offset: usize) {
        let idx = offset & 0x0FFF;
        let data = self.paletteram[idx];
        let r = pal5bit(data >> 10);
        let g = pal5bit(data >> 5);
        let b = pal5bit(data);
        self.palette_rgba[idx] = [r, g, b, 255];
        // Shadow pen (darkened 50%)
        self.palette_rgba[0x2000 + idx] = [r >> 1, g >> 1, b >> 1, 255];

        // Alternate dual-8-bit RRRGGGBB interpretation (used by Emeraldia shadows)
        let ar = ((((data & 0x00E0) >> 5) + ((data & 0xE000) >> 13) * 2) * 255 / 21) as u8;
        let ag = ((((data & 0x001C) >> 2) + ((data & 0x1C00) >> 10) * 2) * 255 / 21) as u8;
        let ab = (((data & 0x0003) + ((data & 0x0300) >> 8) * 2) * 255 / 9) as u8;
        self.palette_rgba[0x1000 + idx] = [ar, ag, ab, 255];
    }

    fn rebuild_all_palette(&mut self) {
        for i in 0..0x1000 {
            self.update_palette_entry(i);
        }
        self.palette_dirty = false;
    }

    fn write_version_info(&mut self) {
        const VER: [u16; 8] = [0x534E, 0x2D41, 0x4942, 0x534F, 0x7620, 0x7265, 0x2E31, 0x3133];
        for (i, &w) in VER.iter().enumerate() {
            let off = 0x1000 + i * 2;
            let [hi, lo] = w.to_be_bytes();
            self.workram[off] = hi;
            self.workram[off + 1] = lo;
        }
    }

    /// Clean-room built-in C69/C70 HLE boot & VBLANK service when no MCU ROM is supplied.
    fn hle_boot_68k(&mut self) {
        // Check if prgrom begins with a valid 68000 reset vector table (PC in 0xC00000..0xE00000).
        let rom_pc = if self.prgrom.len() >= 8 {
            u32::from_be_bytes([self.prgrom[4], self.prgrom[5], self.prgrom[6], self.prgrom[7]])
        } else {
            0
        };
        if (0x00C0_0000..0x00E0_0000).contains(&rom_pc) && (rom_pc & 1) == 0 {
            let copy_len = self.prgrom.len().min(0x400);
            self.workram[..copy_len].copy_from_slice(&self.prgrom[..copy_len]);
        } else {
            // Standard SSP at top of 512 KiB work RAM and PC at start of program ROM (0xC00000).
            self.workram[0..4].copy_from_slice(&0x0007_F000u32.to_be_bytes());
            self.workram[4..8].copy_from_slice(&0x00C0_0000u32.to_be_bytes());
        }
        self.workram[0xF60] = 0;
        self.workram[0xF61] = 0;
        self.write_version_info();
        self.m68k_released = true;
        self.m68k_release_edge = true;
    }

    /// Clean-room C69/C70 HLE per-frame input & mailbox update (active only when `!has_mcu_rom`).
    fn hle_service_frame(&mut self) {
        // Mark MCU ready (`workram[0x0F60] == 0x0000`).
        self.workram[0xF60] = 0;
        self.workram[0xF61] = 0;

        // Provide version string on demand (`workram[0x0F72] == 7`).
        if self.workram[0xF72] == 7 {
            self.write_version_info();
        }

        // Mirror active-low player and coin inputs into shared I/O area (`0x0F00..0x0F07`).
        // P1 = inputs_mux[2], P2 = inputs_mux[3], DSW/Coins = inputs_mux[1], P4 = inputs_mux[0].
        let p1 = !self.inputs_mux[2];
        let p2 = !self.inputs_mux[3];
        let p3 = !self.input_p3;
        let p4 = !self.inputs_mux[0];
        let dsw = !self.inputs_mux[1];
        self.workram[0xF00] = dsw;
        self.workram[0xF01] = p1;
        self.workram[0xF02] = p2;
        self.workram[0xF03] = p3;
        self.workram[0xF04] = p4;
        self.mailbox[0] = 0;
    }

    #[inline]
    fn write_pal_u16(&mut self, word_off: usize, data: u16, mask: u16) {
        let off = word_off & 0x0FFF;
        self.paletteram[off] = (self.paletteram[off] & !mask) | (data & mask);
        if self.vreg[0x8E / 2] != 0 {
            self.update_palette_entry(off);
        } else {
            self.palette_dirty = true;
        }
    }

    #[inline]
    fn read_gfxram_u16(&self, word_off: usize) -> u16 {
        match self.vreg[0x0C / 2] {
            0x03 => {
                if word_off < 0x4000 {
                    let b = word_off << 1;
                    u16::from_be_bytes([self.shaperam[b], self.shaperam[b + 1]])
                } else {
                    0
                }
            }
            0x02 => {
                let b = (word_off & 0x1FFFF) << 1;
                u16::from_be_bytes([self.cgram[b], self.cgram[b + 1]])
            }
            _ => 0,
        }
    }

    #[inline]
    fn write_gfxram_u16(&mut self, word_off: usize, data: u16, mask: u16) {
        match self.vreg[0x0C / 2] {
            0x03 => {
                if word_off < 0x4000 {
                    let b = word_off << 1;
                    if (mask & 0xFF00) != 0 {
                        self.shaperam[b] = (data >> 8) as u8;
                    }
                    if (mask & 0x00FF) != 0 {
                        self.shaperam[b + 1] = data as u8;
                    }
                }
            }
            0x02 => {
                let b = (word_off & 0x1FFFF) << 1;
                if (mask & 0xFF00) != 0 {
                    self.cgram[b] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.cgram[b + 1] = data as u8;
                }
            }
            _ => {}
        }
    }

    fn blit_setup(format: i32, mode: i32) -> (i32, i32) {
        if mode == 3 {
            match format {
                0x0001 => (0x1000, 0x1000),
                0x0081 => (4 << 3, 36 << 3),
                _ => ((64 - (format >> 2)) << 3, 0x200),
            }
        } else {
            match format {
                0x00BD => (4, 0x120),
                0x008D => (8, 0x120),
                0x0000 => (0x10, 0),
                0x0001 => (0x1000, 0x1000),
                0x0401 => (4 << 6, 36 << 6),
                _ => ((64 - (format >> 5)) << 6, 0x1000),
            }
        }
    }

    fn transfer_word(&mut self, dest: u32, source: u32) -> bool {
        let data = if (0x400000..0xC00000).contains(&source) {
            let off = (source - 0x400000) as usize;
            if off + 1 < self.maskrom.len() {
                u16::from_be_bytes([self.maskrom[off], self.maskrom[off + 1]])
            } else {
                0
            }
        } else if (0xC00000..0xE00000).contains(&source) {
            let off = (source - 0xC00000) as usize;
            if off + 1 < self.prgrom.len() {
                u16::from_be_bytes([self.prgrom[off], self.prgrom[off + 1]])
            } else {
                0
            }
        } else if (0x1000..0x80000).contains(&source) {
            let off = source as usize;
            u16::from_be_bytes([self.workram[off], self.workram[off + 1]])
        } else {
            return false;
        };

        if (0xF00000..0xF02000).contains(&dest) {
            self.write_pal_u16(((dest - 0xF00000) >> 1) as usize, data, 0xFFFF);
        } else if (0xF40000..0xF80000).contains(&dest) {
            self.write_gfxram_u16(((dest - 0xF40000) >> 1) as usize, data, 0xFFFF);
        } else if (0xFF0000..0xFFC000).contains(&dest) {
            self.videoram[((dest - 0xFF0000) >> 1) as usize] = data;
        } else if (0xFFF000..0x1000000).contains(&dest) {
            self.spriteram[((dest - 0xFFF000) >> 1) as usize] = data;
        } else if (0x1E00000..0x1E04000).contains(&dest) {
            self.write_pal_u16(((dest - 0x1E00000) >> 1) as usize, data, 0xFFFF);
        } else {
            return false;
        }
        true
    }

    fn execute_blit(&mut self) {
        let src1 = i32::from(self.vreg[0x01]);
        let dst1 = i32::from(self.vreg[0x04]);
        let gfxbank = i32::from(self.vreg[0x06]);

        let mut src_base =
            2 * (0x00FF_FFFF & ((u32::from(self.vreg[0x07]) << 16) | u32::from(self.vreg[0x08])));
        let mut dst_base =
            2 * (0x00FF_FFFF & ((u32::from(self.vreg[0x09]) << 16) | u32::from(self.vreg[0x0A])));
        let mut num_bytes = i32::from(self.vreg[0x0B]);
        if (num_bytes & 1) != 0 {
            num_bytes += 1;
        }
        if dst_base < 0xF00000 {
            dst_base = dst_base.wrapping_add(0xF40000);
        }

        let (dst_bpr, dst_pitch) = Self::blit_setup(dst1, gfxbank);
        let (src_bpr, src_pitch) = Self::blit_setup(src1, gfxbank);
        if dst_bpr <= 0 || src_bpr <= 0 {
            return;
        }

        let mut dst_off = 0i32;
        let mut src_off = 0i32;
        while num_bytes > 0 {
            if !self.transfer_word(
                dst_base.wrapping_add(dst_off as u32),
                src_base.wrapping_add(src_off as u32),
            ) {
                return;
            }
            num_bytes -= 2;
            dst_off += 2;
            if dst_off >= dst_bpr {
                dst_base = dst_base.wrapping_add(dst_pitch as u32);
                dst_off = 0;
            }
            src_off += 2;
            if src_off >= src_bpr {
                src_base = src_base.wrapping_add(src_pitch as u32);
                src_off = 0;
            }
        }
    }

    fn write_vreg_u16(&mut self, word_off: usize, data: u16, mask: u16) {
        let off = word_off & 0x7F;
        self.vreg[off] = (self.vreg[off] & !mask) | (data & mask);
        match off {
            0x0C => self.execute_blit(),           // 0x18 / 2
            0x0D => self.enable_interrupts = true, // 0x1A / 2
            _ => {}
        }
    }
}

struct Na1M68kBus<'a>(&'a mut Na1State);

impl M68kBus for Na1M68kBus<'_> {
    #[inline(always)]
    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFE;
        // Fast-first ROM and RAM checks
        if a < 0x080000 {
            let i = a as usize;
            return u16::from_be_bytes([self.0.workram[i], self.0.workram[i + 1]]);
        }
        if (0xC00000..0xE00000).contains(&a) {
            let i = (a - 0xC00000) as usize;
            if i + 1 < self.0.prgrom.len() {
                return u16::from_be_bytes([self.0.prgrom[i], self.0.prgrom[i + 1]]);
            }
            return 0;
        }
        if (0x400000..0xC00000).contains(&a) {
            let i = (a - 0x400000) as usize;
            if i + 1 < self.0.maskrom.len() {
                return u16::from_be_bytes([self.0.maskrom[i], self.0.maskrom[i + 1]]);
            }
            return 0;
        }
        if (0xFF0000..0xFFC000).contains(&a) {
            return self.0.videoram[((a - 0xFF0000) >> 1) as usize];
        }
        if (0xFFE000..0xFFF000).contains(&a) {
            return self.0.scroll[((a - 0xFFE000) >> 1) as usize];
        }
        if a >= 0xFFF000 {
            return self.0.spriteram[((a - 0xFFF000) >> 1) as usize];
        }
        if (0xFFC000..0xFFE000).contains(&a) {
            let i = (a - 0xFFC000) as usize;
            return u16::from_be_bytes([self.0.extra_vram[i], self.0.extra_vram[i + 1]]);
        }
        if (0x3F8000..0x400000).contains(&a) {
            return self.0.mailbox[((a >> 1) & 7) as usize];
        }
        if (0xE00000..0xE04000).contains(&a) {
            let idx = ((a - 0xE00000) >> 1) as usize;
            let mask = self.0.eeprom.len() - 1;
            return u16::from(self.0.eeprom[idx & mask]);
        }
        if (0xE40000..0xE40010).contains(&a) {
            let off = ((a - 0xE40000) >> 1) as usize;
            return read_custom_key(
                self.0.game,
                off,
                &mut self.0.rng_state,
                &mut self.0.key_count,
                &mut self.0.key_val,
            );
        }
        if (0xEFFF00..0xF00000).contains(&a) {
            return self.0.vreg[((a - 0xEFFF00) >> 1) as usize];
        }
        if (0xF00000..0xF02000).contains(&a) {
            return self.0.paletteram[((a - 0xF00000) >> 1) as usize];
        }
        if (0xF40000..0xF80000).contains(&a) {
            return self.0.read_gfxram_u16(((a - 0xF40000) >> 1) as usize);
        }
        if self.0.game == Na1GameType::Xday2 && a == 0xD80000 {
            return 0x0003; // Printer ready + battery OK
        }
        0
    }

    #[inline(always)]
    fn read_byte(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x080000 {
            return self.0.workram[a as usize];
        }
        if (0xC00000..0xE00000).contains(&a) {
            return self.0.prgrom.get((a - 0xC00000) as usize).copied().unwrap_or(0);
        }
        if (0x400000..0xC00000).contains(&a) {
            return self.0.maskrom.get((a - 0x400000) as usize).copied().unwrap_or(0);
        }
        if self.0.game == Na1GameType::Xday2 && a == 0xD80001 {
            return 0x03;
        }
        let w = self.read_word(a & !1, at);
        if (a & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
    }

    #[inline(always)]
    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        let a = addr & 0x00FF_FFFE;
        if a < 0x080000 {
            let i = a as usize;
            let [hi, lo] = val.to_be_bytes();
            self.0.workram[i] = hi;
            self.0.workram[i + 1] = lo;
            return;
        }
        if (0xFF0000..0xFFC000).contains(&a) {
            self.0.videoram[((a - 0xFF0000) >> 1) as usize] = val;
            return;
        }
        if (0xFFE000..0xFFF000).contains(&a) {
            self.0.scroll[((a - 0xFFE000) >> 1) as usize] = val;
            return;
        }
        if a >= 0xFFF000 {
            self.0.spriteram[((a - 0xFFF000) >> 1) as usize] = val;
            return;
        }
        if (0xFFC000..0xFFE000).contains(&a) {
            let i = (a - 0xFFC000) as usize;
            let [hi, lo] = val.to_be_bytes();
            self.0.extra_vram[i] = hi;
            self.0.extra_vram[i + 1] = lo;
            return;
        }
        if (0x3F8000..0x400000).contains(&a) {
            let slot = ((a >> 1) & 7) as usize;
            if ((a - 0x3F8000) >> 1) == 4 {
                self.0.mcu_irq0_pending = true;
            }
            self.0.mailbox[slot] = val;
            if matches!(self.0.game, Na1GameType::Numanath | Na1GameType::Knckhead)
                && self.0.workram[0xF72] == 7
            {
                self.0.write_version_info();
            }
            return;
        }
        if (0xE00000..0xE04000).contains(&a) {
            let idx = ((a - 0xE00000) >> 1) as usize;
            let mask = self.0.eeprom.len() - 1;
            self.0.eeprom[idx & mask] = val as u8;
            return;
        }
        if (0xEFFF00..0xF00000).contains(&a) {
            self.0.write_vreg_u16(((a - 0xEFFF00) >> 1) as usize, val, 0xFFFF);
            return;
        }
        if (0xF00000..0xF02000).contains(&a) {
            self.0.write_pal_u16(((a - 0xF00000) >> 1) as usize, val, 0xFFFF);
            return;
        }
        if (0xF40000..0xF80000).contains(&a) {
            self.0.write_gfxram_u16(((a - 0xF40000) >> 1) as usize, val, 0xFFFF);
            return;
        }
        if self.0.game == Na1GameType::Zelos && a == 0xD00000 {
            self.0.zelos_ctrl = val;
        }
    }

    #[inline(always)]
    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        if a < 0x080000 {
            self.0.workram[a as usize] = val;
            return;
        }
        let word_off = ((a & !1) >> 1) as usize;
        let (data, mask) =
            if (a & 1) == 0 { (u16::from(val) << 8, 0xFF00) } else { (u16::from(val), 0x00FF) };
        if (0xFF0000..0xFFC000).contains(&a) {
            let idx = ((a - 0xFF0000) >> 1) as usize;
            self.0.videoram[idx] = (self.0.videoram[idx] & !mask) | data;
        } else if (0xFFE000..0xFFF000).contains(&a) {
            let idx = ((a - 0xFFE000) >> 1) as usize;
            self.0.scroll[idx] = (self.0.scroll[idx] & !mask) | data;
        } else if a >= 0xFFF000 {
            let idx = ((a - 0xFFF000) >> 1) as usize;
            self.0.spriteram[idx] = (self.0.spriteram[idx] & !mask) | data;
        } else if (0xFFC000..0xFFE000).contains(&a) {
            self.0.extra_vram[(a - 0xFFC000) as usize] = val;
        } else if (0x3F8000..0x400000).contains(&a) {
            let slot = word_off & 7;
            if ((a - 0x3F8000) >> 1) == 4 {
                self.0.mcu_irq0_pending = true;
            }
            self.0.mailbox[slot] = (self.0.mailbox[slot] & !mask) | data;
        } else if (0xE00000..0xE04000).contains(&a) && (a & 1) == 1 {
            let idx = ((a - 0xE00000) >> 1) as usize;
            let emask = self.0.eeprom.len() - 1;
            self.0.eeprom[idx & emask] = val;
        } else if (0xEFFF00..0xF00000).contains(&a) {
            self.0.write_vreg_u16(((a - 0xEFFF00) >> 1) as usize, data, mask);
        } else if (0xF00000..0xF02000).contains(&a) {
            self.0.write_pal_u16(((a - 0xF00000) >> 1) as usize, data, mask);
        } else if (0xF40000..0xF80000).contains(&a) {
            self.0.write_gfxram_u16(((a - 0xF40000) >> 1) as usize, data, mask);
        }
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if (self.0.m68k_irq_mask & (1 << 4)) != 0 {
            4
        } else if (self.0.m68k_irq_mask & (1 << 3)) != 0 {
            3
        } else {
            0
        }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        self.0.m68k_irq_mask &= !(1 << level);
        None
    }
}

struct Na1McuBus<'a>(&'a mut Na1State);

impl M377Bus for Na1McuBus<'_> {
    #[inline(always)]
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0x00FF_FFFF;
        if (0x00C000..=0x00FFFF).contains(&a) {
            return self.0.mcu_rom.get((a - 0x00C000) as usize).copied().unwrap_or(0);
        }
        if (0x003000..=0x00AFFF).contains(&a) {
            return self.0.mcu_ram[(a - 0x003000) as usize];
        }
        if (0x200000..=0x27FFFF).contains(&a) {
            return self.0.workram[(a - 0x200000) as usize];
        }
        if (0x002000..=0x002FFF).contains(&a) {
            return self.0.workram[(a - 0x002000) as usize];
        }
        if (0x001000..=0x001FFF).contains(&a) {
            return self.0.c219.read_reg(((a & 0x1FF) ^ 1) as u16);
        }
        if (0x000800..=0x000FFF).contains(&a) {
            let w = self.0.mailbox[((a >> 1) & 7) as usize];
            return if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 };
        }
        0
    }

    #[inline(always)]
    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0x00FF_FFFF;
        if (0x003000..=0x00AFFF).contains(&a) {
            self.0.mcu_ram[(a - 0x003000) as usize] = val;
        } else if (0x200000..=0x27FFFF).contains(&a) {
            self.0.workram[(a - 0x200000) as usize] = val;
        } else if (0x002000..=0x002FFF).contains(&a) {
            self.0.workram[(a - 0x002000) as usize] = val;
        } else if (0x001000..=0x001FFF).contains(&a) {
            self.0.c219.write_reg(((a & 0x1FF) ^ 1) as u16, val);
        } else if (0x000800..=0x000FFF).contains(&a) {
            let slot = ((a >> 1) & 7) as usize;
            if (a & 1) == 0 {
                self.0.mailbox[slot] = (self.0.mailbox[slot] & 0xFF00) | u16::from(val);
            } else {
                self.0.mailbox[slot] = (self.0.mailbox[slot] & 0x00FF) | (u16::from(val) << 8);
            }
        }
    }

    fn read_port(&mut self, port: u8) -> u8 {
        match port {
            4 => self.0.mcu_port4,
            5 => self.0.mcu_port5,
            6 => 0,
            7 => {
                if (self.0.mcu_port6 & 0x80) == 0 {
                    self.0.inputs_mux[usize::from((self.0.mcu_port6 >> 5) & 3)]
                } else {
                    0xFF
                }
            }
            8 => self.0.mcu_port8,
            _ => 0xFF,
        }
    }

    fn write_port(&mut self, port: u8, val: u8) {
        match port {
            4 => {
                if (val & 0x08) != 0 && (self.0.mcu_port4 & 0x08) == 0 {
                    self.0.m68k_released = true;
                    self.0.m68k_release_edge = true;
                }
                self.0.mcu_port4 = val;
            }
            5 => {
                // Bit 0 mirrors bit 1 (checked by C69 BIOS)
                self.0.mcu_port5 = (val & 0xFE) | ((val & 0x02) >> 1);
            }
            6 => self.0.mcu_port6 = val,
            8 => self.0.mcu_port8 = val,
            _ => {}
        }
    }

    fn read_adc(&mut self, channel: u8) -> u16 {
        const BIT_MAP: [u8; 8] = [6, 5, 4, 0, 1, 2, 3, 7];
        let bit = BIT_MAP[usize::from(channel & 7)];
        if ((self.0.input_p3 >> bit) & 1) != 0 { 0x03FF } else { 0x0000 }
    }

    /// The program ROM, the MCU RAM, the work RAM shared with the 68000 and the mailbox (the
    /// 68000 runs only between this MCU's runs; MAME `namcona1.cpp` `namcona1_mcu_map`).
    /// Interrupts are raised only between runs.
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(
            addr & 0x00FF_FFFF,
            0x000800..=0x000FFF | 0x002000..=0x002FFF | 0x003000..=0x00AFFF | 0x00C000..=0x00FFFF
                | 0x200000..=0x27FFFF
        )
    }
}

/// Namco NA-1 / NA-2 arcade board driver.
pub struct NamcoNa1Driver {
    desc: &'static RomSetDesc,
    maincpu: M68kCpu,
    mcu: M37710,
    state: Na1State,
    pen_buf: Vec<u16>,
    pri_buf: Vec<u8>,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    c219_buf: Vec<i16>,
    audio_frac: f64,
    cpu_speed_pct: u32,
}

impl NamcoNa1Driver {
    /// Creates a new `namcona1` driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the main 68000 program ROM is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let prgrom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing maincpu ROM region".to_owned())?
            .to_vec();
        let maskrom =
            rom_set.region("maskrom").map(<[u8]>::to_vec).unwrap_or_else(|| vec![0; 0x800000]);
        let mcu_rom = rom_set.region("mcu").map(<[u8]>::to_vec).unwrap_or_default();
        let has_mcu_rom = mcu_rom.len() >= 0x4000 && mcu_rom.iter().any(|&b| b != 0);

        let game = Na1GameType::from_shortname(rom_set.desc.shortname);
        let eeprom_size = if game == Na1GameType::Xday2 { 0x2000 } else { 0x0800 };
        let mut eeprom = vec![0xFFu8; eeprom_size];
        if let Some(ep) = rom_set.region("eeprom") {
            let n = ep.len().min(eeprom_size);
            if ep[..n].iter().any(|&b| b != 0xFF) {
                eeprom[..n].copy_from_slice(&ep[..n]);
            }
        }

        let mut c219 = NamcoC140::new(C140Variant::C219);
        c219.set_c219_byte_swap(false);

        let state = Na1State {
            game,
            prgrom,
            maskrom,
            mcu_rom,
            has_mcu_rom,
            workram: vec![0; 0x80000],
            mcu_ram: vec![0; 0x8000],
            eeprom,
            vreg: [0; 0x80],
            paletteram: vec![0; 0x1000],
            palette_rgba: vec![[0, 0, 0, 255]; 0x3000],
            palette_dirty: false,
            cgram: vec![0; 0x40000],
            shaperam: vec![0; 0x8000],
            videoram: vec![0; 0x6000],
            extra_vram: vec![0; 0x2000],
            scroll: vec![0; 0x800],
            spriteram: vec![0; 0x800],
            mailbox: [0; 8],
            mcu_irq0_pending: false,
            mcu_port4: 0,
            mcu_port5: 1,
            mcu_port6: 0,
            mcu_port8: 0,
            m68k_released: false,
            m68k_release_edge: false,
            enable_interrupts: false,
            m68k_irq_mask: 0,
            rng_state: 0x1357_9BDF,
            key_count: 0,
            key_val: 0,
            inputs_mux: [0xFF; 4],
            input_p3: 0xFF,
            c219,
            zelos_ctrl: 0,
        };

        let mut drv = Self {
            desc: rom_set.desc,
            maincpu: M68kCpu::new(),
            mcu: M37710::new(M377Variant::M37702),
            state,
            pen_buf: vec![0; SCREEN_PIXELS],
            pri_buf: vec![0; SCREEN_PIXELS],
            rgba: vec![0; SCREEN_PIXELS * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            c219_buf: Vec::with_capacity(2048),
            audio_frac: 0.0,
            cpu_speed_pct: config.cpu_speed_percent.clamp(50, 200),
        };
        drv.reset();
        Ok(drv)
    }

    fn pack_player(pad: ArcadePad, axis: [i16; 4], is_quiz: bool) -> u8 {
        let mut v = 0xFFu8;
        if is_quiz {
            if pad.has(ArcadePad::BTN4) || pad.has(ArcadePad::RIGHT) {
                v &= !0x01;
            }
            if pad.has(ArcadePad::BTN3) || pad.has(ArcadePad::LEFT) {
                v &= !0x02;
            }
            if pad.has(ArcadePad::BTN2) || pad.has(ArcadePad::DOWN) {
                v &= !0x04;
            }
            if pad.has(ArcadePad::BTN1) || pad.has(ArcadePad::UP) {
                v &= !0x08;
            }
        } else {
            if pad.has(ArcadePad::RIGHT) || axis[0] > 10_000 {
                v &= !0x01;
            }
            if pad.has(ArcadePad::LEFT) || axis[0] < -10_000 {
                v &= !0x02;
            }
            if pad.has(ArcadePad::DOWN) || axis[1] < -10_000 {
                v &= !0x04;
            }
            if pad.has(ArcadePad::UP) || axis[1] > 10_000 {
                v &= !0x08;
            }
            if pad.has(ArcadePad::BTN1) {
                v &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                v &= !0x20;
            }
            if pad.has(ArcadePad::BTN3) {
                v &= !0x40;
            }
        }
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let q = self.state.game.is_quiz();
        let p1 = Self::pack_player(input.pads[0], input.axes[0], q);
        let p2 = Self::pack_player(input.pads[1], input.axes[1], q);
        let p3 = Self::pack_player(input.pads[2], input.axes[2], q);
        let p4 = Self::pack_player(input.pads[3], input.axes[3], q);

        let mut dsw = 0xFFu8;
        if input.pads[3].has(ArcadePad::COIN) {
            dsw &= !0x04;
        }
        if input.pads[2].has(ArcadePad::COIN) {
            dsw &= !0x08;
        }
        if input.pads[1].has(ArcadePad::COIN) {
            dsw &= !0x10;
        }
        if input.pads[0].has(ArcadePad::COIN) {
            dsw &= !0x20;
        }
        if input.service_active || input.pads[0].has(ArcadePad::TEST) {
            dsw &= !0x40;
        }
        if input.pads[0].has(ArcadePad::SERVICE) {
            dsw &= !0x80;
        }

        // Muxed order from MAME: { P4, DSW, P1, P2 }
        self.state.inputs_mux = [p4, dsw, p1, p2];
        self.state.input_p3 = p3;
    }

    #[allow(clippy::too_many_arguments)]
    fn render_tilemap_line(
        &mut self,
        which: usize,
        line: i32,
        scrollx: i32,
        scrolly: i32,
        min_x: usize,
        max_x_excl: usize,
        prival: u8,
    ) {
        let fb_y = (line - VIS_Y_START) as usize;
        let dst_row = fb_y * SCREEN_W;
        let use_4bpp = (self.state.vreg[0xBC / 2] & (1u16 << which)) != 0;
        let pal_layer = (self.state.vreg[0xB0 / 2 + which] & 0x0F) << 8;
        let vram_base = which << 12;

        let map_y = (line + scrolly) as usize & 511;
        let tile_row = map_y >> 3;
        let fine_y = map_y & 7;
        let vram_row = vram_base + (tile_row << 6);

        let mut x = min_x;
        while x < max_x_excl {
            let map_x = (x as i32 + scrollx) as usize & 511;
            let tile_col = map_x >> 3;
            let fine_x = map_x & 7;
            let run = (8 - fine_x).min(max_x_excl - x);

            let entry = self.state.videoram[vram_row + tile_col];
            let tile = usize::from(entry & 0x0FFF);
            let opaque = (entry & 0x8000) != 0;
            let mask_byte = if opaque { 0xFF } else { self.state.shaperam[(tile << 3) + fine_y] };

            if mask_byte != 0 {
                let color_off = if use_4bpp { ((entry & 0x7000) >> 12) << 4 } else { 0 };
                let pal_base = pal_layer.wrapping_add(color_off);
                let gfx_off = (tile << 6) + (fine_y << 3);
                let gfx_row = &self.state.cgram[gfx_off..gfx_off + 8];
                let dst_pen = &mut self.pen_buf[dst_row + x..dst_row + x + run];
                let dst_pri = &mut self.pri_buf[dst_row + x..dst_row + x + run];

                if mask_byte == 0xFF {
                    if use_4bpp {
                        for i in 0..run {
                            dst_pen[i] =
                                pal_base.wrapping_add(u16::from(gfx_row[fine_x + i] & 0x0F));
                            dst_pri[i] = prival;
                        }
                    } else {
                        for i in 0..run {
                            dst_pen[i] = pal_base.wrapping_add(u16::from(gfx_row[fine_x + i]));
                            dst_pri[i] = prival;
                        }
                    }
                } else if use_4bpp {
                    for i in 0..run {
                        let px = fine_x + i;
                        if (mask_byte & (0x80 >> px)) != 0 {
                            dst_pen[i] = pal_base.wrapping_add(u16::from(gfx_row[px] & 0x0F));
                            dst_pri[i] = prival;
                        }
                    }
                } else {
                    for i in 0..run {
                        let px = fine_x + i;
                        if (mask_byte & (0x80 >> px)) != 0 {
                            dst_pen[i] = pal_base.wrapping_add(u16::from(gfx_row[px]));
                            dst_pri[i] = prival;
                        }
                    }
                }
            }
            x += run;
        }
    }

    fn render_roz(&mut self, min_x: i32, max_x: i32, min_y: i32, max_y: i32, prival: u8) {
        let incxx = i32::from(self.state.vreg[0xC0 / 2] as i16) << 8;
        let incxy = i32::from(self.state.vreg[0xC2 / 2] as i16) << 8;
        let incyx = i32::from(self.state.vreg[0xC4 / 2] as i16) << 8;
        let incyy = i32::from(self.state.vreg[0xC6 / 2] as i16) << 8;
        let xoffset = i32::from(self.state.vreg[0xC8 / 2] as i16);
        let yoffset = i32::from(self.state.vreg[0xCA / 2] as i16);
        let startx = (xoffset << 12)
            .wrapping_add(incxx.wrapping_mul(46))
            .wrapping_add(incyx.wrapping_mul(-8));
        let starty = (yoffset << 12)
            .wrapping_add(incxy.wrapping_mul(46))
            .wrapping_add(incyy.wrapping_mul(-8));

        let use_4bpp = (self.state.vreg[0xBC / 2] & 0x10) != 0;
        let pal_layer = (self.state.vreg[0xBA / 2] & 0x0F) << 8;

        let mut row_sx = startx
            .wrapping_add(min_x.wrapping_mul(incxx))
            .wrapping_add(min_y.wrapping_mul(incyx)) as u32;
        let mut row_sy = starty
            .wrapping_add(min_x.wrapping_mul(incxy))
            .wrapping_add(min_y.wrapping_mul(incyy)) as u32;

        for line in min_y..=max_y {
            let mut cx = row_sx;
            let mut cy = row_sy;
            let dst_row = ((line - VIS_Y_START) as usize) * SCREEN_W;
            for x in (min_x as usize)..=(max_x as usize) {
                let xpos = (cx >> 16) as i32;
                let ypos = (cy >> 16) as i32;
                if (0..512).contains(&xpos) && (0..512).contains(&ypos) {
                    let c = (xpos >> 3) as usize;
                    let r = (ypos >> 3) as usize;
                    let data = self.state.videoram[0x4000 + ((r >> 2) << 6) + (c >> 2)];
                    let tile = (usize::from(data & 0x0FBF) + (c & 3) + ((r & 3) << 6)) & 0x0FFF;
                    let opaque = (data & 0x8000) != 0;
                    let fx = (xpos & 7) as usize;
                    let fy = (ypos & 7) as usize;
                    let vis = opaque || (self.state.shaperam[(tile << 3) + fy] & (0x80 >> fx)) != 0;
                    if vis {
                        let raw_px = self.state.cgram[(tile << 6) + (fy << 3) + fx];
                        let pen = if use_4bpp {
                            let color_off = ((data & 0x7000) >> 12) << 4;
                            pal_layer.wrapping_add(color_off).wrapping_add(u16::from(raw_px & 0x0F))
                        } else {
                            pal_layer.wrapping_add(u16::from(raw_px))
                        };
                        self.pen_buf[dst_row + x] = pen;
                        self.pri_buf[dst_row + x] = prival;
                    }
                }
                cx = cx.wrapping_add(incxx as u32);
                cy = cy.wrapping_add(incxy as u32);
            }
            row_sx = row_sx.wrapping_add(incyx as u32);
            row_sy = row_sy.wrapping_add(incyy as u32);
        }
    }

    fn render_sprites(&mut self, min_x: i32, max_x: i32, min_y: i32, max_y: i32) {
        let bank_off = if (self.state.vreg[0x22 / 2] & 1) != 0 { 0x400 } else { 0 };
        for which in 0..256usize {
            let base = bank_off + which * 4;
            let ypos = self.state.spriteram[base];
            let tile_w = self.state.spriteram[base + 1];
            let color_w = self.state.spriteram[base + 2];
            let xpos = self.state.spriteram[base + 3];

            let priority = (color_w & 7) as u8;
            let width = usize::from(((color_w >> 12) & 3) + 1);
            let height = usize::from(((ypos >> 12) & 7) + 1);
            let flipy = (ypos & 0x8000) != 0;
            let flipx = (color_w & 0x8000) != 0;
            let shadow = (color_w & 0x4000) != 0;
            let opaque = (tile_w & 0x8000) != 0;
            let bpp4 = (color_w & 8) != 0;
            let pal_idx = if bpp4 {
                (color_w & 0x00F0) | ((color_w & 0x0F00) >> 8)
            } else {
                (color_w & 0x00F0) >> 4
            };
            let pal_base = if bpp4 { pal_idx << 4 } else { pal_idx << 8 };
            let is_true_shadow =
                shadow && ((bpp4 && pal_idx == 0xFF) || (!bpp4 && pal_idx == 0x0F));
            let base_tile = usize::from(tile_w & 0x0FFF);

            for row in 0..height {
                let mut sy = i32::from(ypos & 0x1FF) - 30 + 32;
                sy += (if flipy { height - 1 - row } else { row } as i32) << 3;
                sy = ((sy + 8) & 0x1FF) - 8;
                if sy + 8 <= min_y || sy > max_y {
                    continue;
                }

                for col in 0..width {
                    let mut sx = i32::from(xpos & 0x1FF) - 10;
                    sx += (if flipx { width - 1 - col } else { col } as i32) << 3;
                    sx = ((sx + 16) & 0x1FF) - 8;
                    if sx + 8 <= min_x || sx > max_x {
                        continue;
                    }

                    let code = (base_tile + (row << 6) + col) & 0x0FFF;
                    let py_start = (min_y - sy).max(0) as usize;
                    let py_end = (max_y - sy + 1).min(8) as usize;
                    let px_start = (min_x - sx).max(0) as usize;
                    let px_end = (max_x - sx + 1).min(8) as usize;

                    for py in py_start..py_end {
                        let ty = if flipy { 7 - py } else { py };
                        let mask_byte =
                            if opaque { 0xFF } else { self.state.shaperam[(code << 3) + ty] };
                        if mask_byte == 0 {
                            continue;
                        }
                        let gfx_row =
                            &self.state.cgram[(code << 6) + (ty << 3)..(code << 6) + (ty << 3) + 8];
                        let fb_y = (sy + py as i32 - VIS_Y_START) as usize;
                        let dst_row = fb_y * SCREEN_W;

                        for px in px_start..px_end {
                            let tx = if flipx { 7 - px } else { px };
                            if opaque || (mask_byte & (0x80 >> tx)) != 0 {
                                let dst_idx = dst_row + (sx + px as i32) as usize;
                                if self.pri_buf[dst_idx] <= priority {
                                    if is_true_shadow {
                                        self.pen_buf[dst_idx] =
                                            0x2000 | (self.pen_buf[dst_idx] & 0x0FFF);
                                    } else {
                                        let raw_c = if bpp4 {
                                            u16::from(gfx_row[tx] & 0x0F)
                                        } else {
                                            u16::from(gfx_row[tx])
                                        };
                                        let pen = pal_base.wrapping_add(raw_c) & 0x0FFF;
                                        self.pen_buf[dst_idx] =
                                            if shadow { pen + 0x1000 } else { pen };
                                    }
                                }
                                self.pri_buf[dst_idx] = 0xFF;
                            }
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self) {
        let bg_pen = (self.state.vreg[0xBA / 2] & 0x0F) << 8;
        self.pen_buf.fill(bg_pen);
        self.pri_buf.fill(0);

        let min_x = (i32::from(self.state.vreg[0x80 / 2]) - 0x48).max(0);
        let max_x = (i32::from(self.state.vreg[0x82 / 2]) - 0x48 - 1).min(SCREEN_W as i32 - 1);
        let min_y = i32::from(self.state.vreg[0x84 / 2]).max(VIS_Y_START);
        let max_y =
            (i32::from(self.state.vreg[0x86 / 2]) - 1).min(VIS_Y_START + SCREEN_H as i32 - 1);

        if self.state.vreg[0x8E / 2] != 0 && min_x <= max_x && min_y <= max_y {
            if self.state.palette_dirty {
                self.state.rebuild_all_palette();
            }

            let min_xu = min_x as usize;
            let max_x_excl = (max_x + 1) as usize;

            for priority in 0..8u8 {
                for which in (0..=4usize).rev() {
                    let reg_pri = if which == 4 {
                        (self.state.vreg[0xA0 / 2 + 5] & 7) as u8
                    } else {
                        (self.state.vreg[0xA0 / 2 + which] & 7) as u8
                    };
                    if reg_pri != priority {
                        continue;
                    }
                    if which == 4 {
                        self.render_roz(min_x, max_x, min_y, max_y, priority);
                    } else {
                        let xadjust = 0x3A - (which as i32) * 2;
                        let mut scrollx = xadjust;
                        let mut scrolly = 0i32;
                        let scroll_base = which * 0x200;

                        for line in 0..256i32 {
                            let xdata = i32::from(self.state.scroll[scroll_base + line as usize]);
                            let ydata =
                                i32::from(self.state.scroll[scroll_base + 0x100 + line as usize]);
                            if xdata != 0 {
                                if (xdata & 0x4000) != 0 {
                                    scrollx = xadjust + xdata;
                                } else {
                                    scrollx += xdata & 0x1FF;
                                }
                            }
                            if (ydata & 0x4000) != 0 {
                                scrolly = (ydata - line) & 0x1FF;
                            }
                            if line >= min_y && line <= max_y {
                                if xdata == 0xC001 {
                                    // Numan Athletics direct pixel line mode
                                    let fb_y = (line - VIS_Y_START) as usize;
                                    let dst_row = fb_y * SCREEN_W;
                                    let src_base = (ydata as usize + 25) & 0x5FFF;
                                    for x in (0..SCREEN_W).step_by(2) {
                                        let w = self.state.videoram[(src_base + (x >> 1)) % 0x6000];
                                        if x >= min_xu && x < max_x_excl {
                                            self.pen_buf[dst_row + x] = w >> 8;
                                            self.pri_buf[dst_row + x] = 0xFF;
                                        }
                                        if x + 1 >= min_xu && x + 1 < max_x_excl {
                                            self.pen_buf[dst_row + x + 1] = w & 0xFF;
                                            self.pri_buf[dst_row + x + 1] = 0xFF;
                                        }
                                    }
                                } else {
                                    self.render_tilemap_line(
                                        which, line, scrollx, scrolly, min_xu, max_x_excl, priority,
                                    );
                                }
                            }
                        }
                    }
                }
            }

            self.render_sprites(min_x, max_x, min_y, max_y);
        }

        let pal = self.state.palette_rgba.as_slice();
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        for (dst, &pen) in pixels.iter_mut().zip(self.pen_buf.iter()) {
            let idx = usize::from(pen);
            *dst = if idx < pal.len() { pal[idx] } else { [0, 0, 0, 255] };
        }
    }
}

impl ArcadeDriver for NamcoNa1Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        if self.state.has_mcu_rom {
            "M68000 @ 12.53 MHz + M37710 (C69/C70) + Namco C219 PCM".to_owned()
        } else {
            "M68000 @ 12.53 MHz + C69/C70 HLE + Namco C219 PCM".to_owned()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let frame_cycles = (CYCLES_PER_FRAME * u64::from(self.cpu_speed_pct)) / 100;
        let line_cycles = (frame_cycles / (TOTAL_SCANLINES as u64)).max(1);
        let (_, f_end) = frame::bounds(self.maincpu.cycles(), frame_cycles.max(1));

        for scanline in 0..TOTAL_SCANLINES {
            let target = if scanline + 1 == TOTAL_SCANLINES {
                f_end
            } else {
                self.maincpu.cycles().saturating_add(line_cycles)
            };

            if scanline == 224 {
                self.state.workram[0xF60] = 0;
                self.state.workram[0xF61] = 0;
                if self.state.has_mcu_rom {
                    self.mcu.assert_irq(IrqSource::Int1);
                } else {
                    self.state.hle_service_frame();
                }
                let enabled =
                    if self.state.enable_interrupts { !self.state.vreg[0x1A / 2] } else { 0 };
                if (enabled & 8) != 0 {
                    self.state.m68k_irq_mask |= 1 << 4;
                    self.maincpu.invalidate_irq_cache();
                }
            }

            let posirq_line = usize::from(self.state.vreg[0x8A / 2] & 0xFF);
            if scanline == posirq_line {
                let enabled =
                    if self.state.enable_interrupts { !self.state.vreg[0x1A / 2] } else { 0 };
                if (enabled & 4) != 0 {
                    self.state.m68k_irq_mask |= 1 << 3;
                    self.maincpu.invalidate_irq_cache();
                }
            }

            if self.state.has_mcu_rom {
                if self.state.mcu_irq0_pending {
                    self.state.mcu_irq0_pending = false;
                    self.mcu.assert_irq(IrqSource::Int0);
                }
                let mut mcu_bus = Na1McuBus(&mut self.state);
                self.mcu.run(&mut mcu_bus, line_cycles as u32);
            }

            if self.state.m68k_release_edge {
                self.state.m68k_release_edge = false;
                let mut bus = Na1M68kBus(&mut self.state);
                m68k::reset(&mut self.maincpu, &mut bus);
            }

            if self.state.m68k_released {
                let mut bus = Na1M68kBus(&mut self.state);
                self.maincpu.run(&mut bus, target);
            } else {
                self.maincpu.set_cycles(target);
            }
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            let exact = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_frac;
            let out_frames = exact as usize;
            self.audio_frac = exact - (out_frames as f64);

            self.c219_buf.clear();
            for _ in 0..out_frames {
                let (l, r) = self.state.c219.step_sample(&self.state.workram);
                // MAME routes C219 ch 0 -> right, ch 1 -> left on NA-1
                self.c219_buf.push(r);
                self.c219_buf.push(l);
            }
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_stereo(&self.c219_buf, 256);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.maincpu = M68kCpu::new();
        self.mcu = M37710::new(M377Variant::M37702);
        self.state.workram.fill(0);
        self.state.mcu_ram.fill(0);
        self.state.vreg.fill(0);
        self.state.paletteram.fill(0);
        self.state.palette_rgba.fill([0, 0, 0, 255]);
        self.state.palette_dirty = false;
        self.state.cgram.fill(0);
        self.state.shaperam.fill(0);
        self.state.videoram.fill(0);
        self.state.extra_vram.fill(0);
        self.state.scroll.fill(0);
        self.state.spriteram.fill(0);
        self.state.mailbox.fill(0);
        self.state.mcu_irq0_pending = false;
        self.state.mcu_port4 = 0;
        self.state.mcu_port5 = 1;
        self.state.mcu_port6 = 0;
        self.state.mcu_port8 = 0;
        self.state.m68k_released = false;
        self.state.m68k_release_edge = false;
        self.state.enable_interrupts = false;
        self.state.m68k_irq_mask = 0;
        self.state.rng_state = 0x1357_9BDF;
        self.state.key_count = 0;
        self.state.key_val = 0;
        self.state.c219.reset();
        self.mixer.reset();
        self.audio_frac = 0.0;

        if self.state.has_mcu_rom {
            let mut mcu_bus = Na1McuBus(&mut self.state);
            self.mcu.reset(&mut mcu_bus);
        } else {
            self.state.hle_boot_68k();
            let mut bus = Na1M68kBus(&mut self.state);
            m68k::reset(&mut self.maincpu, &mut bus);
            self.state.m68k_release_edge = false;
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.rgba }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.cpu_speed_pct = config.cpu_speed_percent.clamp(50, 200);
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"NNA1", 1, |io, _| {
            self.maincpu.state(io);
            self.mcu.state(io);
            io.bytes(&mut self.state.workram);
            io.bytes(&mut self.state.mcu_ram);
            io.bytes(&mut self.state.eeprom);
            for v in &mut self.state.vreg {
                v.state(io);
            }
            for p in &mut self.state.paletteram {
                p.state(io);
            }
            self.state.palette_dirty.state(io);
            io.bytes(&mut self.state.cgram);
            io.bytes(&mut self.state.shaperam);
            for w in &mut self.state.videoram {
                w.state(io);
            }
            io.bytes(&mut self.state.extra_vram);
            for w in &mut self.state.scroll {
                w.state(io);
            }
            for w in &mut self.state.spriteram {
                w.state(io);
            }
            for w in &mut self.state.mailbox {
                w.state(io);
            }
            self.state.mcu_irq0_pending.state(io);
            self.state.mcu_port4.state(io);
            self.state.mcu_port5.state(io);
            self.state.mcu_port6.state(io);
            self.state.mcu_port8.state(io);
            self.state.m68k_released.state(io);
            self.state.m68k_release_edge.state(io);
            self.state.enable_interrupts.state(io);
            self.state.m68k_irq_mask.state(io);
            self.state.rng_state.state(io);
            self.state.key_count.state(io);
            self.state.key_val.state(io);
            self.state.zelos_ctrl.state(io);
            self.state.c219.state(io);
            let mut audio_frac_bits = self.audio_frac.to_bits();
            audio_frac_bits.state(io);
            self.audio_frac = f64::from_bits(audio_frac_bits);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_all_palette();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.state.eeprom)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(self.state.eeprom.len());
        self.state.eeprom[..n].copy_from_slice(&data[..n]);
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.workram)
    }

    fn set_firmware_override(&mut self, bytes: Vec<u8>) {
        if bytes.len() >= 0x4000 {
            self.state.mcu_rom = bytes;
            self.state.has_mcu_rom = true;
            self.reset();
        }
    }
}
