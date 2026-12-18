//! Capcom CPS-3 (`capcom/cps3.cpp`) SH-2 arcade board driver.
//!
//! Hardware architecture (audited against MAME `mame0289`
//! `src/mame/capcom/cps3.cpp`, `cps3.h`, `cps3_a.cpp`, `cps3_a.h`,
//! BSD-3-Clause):
//! - CPU: Hitachi SH7604 (SH-2) @ 25 MHz (`6.25 MHz * 4`)
//! - Security: 2-key 32-bit Feistel XOR cipher on the cart boot flash, SIMM1/SIMM2 program
//!   flash, and opcode fetches (pre-decrypted at load time; caches never
//!   serialized in savestates)
//! - Memory: 512 KiB cart boot flash (`0x0000_0000`, our boot program: `cps3_bios`), 512 KiB main RAM
//!   (`0x0200_0000`), 1 KiB FRAM (`0x0300_0000`), 512 KiB sprite/tilemap RAM
//!   (`0x0400_0000`), 256 KiB / 131,072-entry 15-bit CRAM (`0x0408_0000`),
//!   8 MiB banked character RAM (`0x0410_0000`), 32 KiB SS foreground RAM
//!   (`0x0504_0000`), 128-byte EEPROM (`0x0500_1000`), up to 16 MiB program
//!   SIMM flash (`0x0600_0000`) and up to 64 MiB graphics/audio SIMM flash
//!   (`0x0420_0000` banked)
//! - Video: CPS-3 PPU with 4 scroll/linescroll tilemaps, zoomed sprites with
//!   palette-index blending, fullscreen framebuffer zoom, dynamic 384x224 /
//!   496x224 width switching, and 8x8x4bpp SS foreground overlay
//! - Audio: Custom 16-channel 8-bit PCM sound ASIC (`42.954545 MHz / 3`,
//!   sample rate `~37,286.93 Hz`) with stereo speaker routing
//! - Inputs: 6-button fighting cabinet layout (2 players, 6 action buttons,
//!   start, coin, service, and test)

use cab_board::{ArcadeDriver, ArcadePad, CpuMode, DriverConfig, FrameInput, VideoFrame, frame};
use cab_rom::LoadedRomSet;
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_sh2::{Bus as Sh2Bus, Plain, Sh2};
use forge_state::{StateIo, Stateful};

mod scsi;
pub mod watch;

use super::common::{effective_pad, frame_audio_samples};
use super::cps3_bios::{self, BIOS_SIZE};
use super::cps3_manifest::{Cps3Meta, cart_for, meta_for};

/// SH7604 CPU clock frequency (25 MHz = 6.25 MHz x 4).
pub const CPU_CLOCK_HZ: u64 = 25_000_000;

/// Video refresh numerator (`42.954545 MHz`).
pub const REFRESH_NUM: u64 = 42_954_545;

/// Video refresh denominator (`6 * 455 * 264 = 720,720`).
pub const REFRESH_DEN: u64 = 6 * 455 * 264;

/// Custom CPS-3 sound ASIC sample rate numerator (`42.954545 MHz`).
pub const SOUND_RATE_NUM: u64 = 42_954_545;

/// Custom CPS-3 sound ASIC sample rate denominator (`3 * 384 = 1,152`, ~37,286.93 Hz).
pub const SOUND_RATE_DEN: u64 = 3 * 384;

const MAIN_RAM_SIZE: usize = 0x08_0000;
const FRAM_SIZE: usize = 0x0400;
const SPRITE_RAM_WORDS: usize = 0x08_0000 / 4;
const CRAM_ENTRIES: usize = 0x2_0000;
const CHAR_RAM_SIZE: usize = 0x80_0000;
const SS_RAM_SIZE: usize = 0x8000;
const USER4_SIZE: usize = 0x100_0000;
const USER5_SIZE: usize = 0x400_0000;

/// Granularity of the flash a savestate carries: blocks of the linear SIMM images that
/// were programmed or erased since the set was loaded.
const FLASH_BLOCK: usize = 0x2_0000;
const USER4_BLOCKS: usize = USER4_SIZE / FLASH_BLOCK;
const FLASH_BLOCKS: usize = USER4_BLOCKS + USER5_SIZE / FLASH_BLOCK;

const DEFAULT_WIDTH: usize = 384;
const MAX_WIDTH: usize = 512;
const SCREEN_HEIGHT: usize = 224;
const RB_WIDTH: usize = MAX_WIDTH * 2;
const RB_HEIGHT: usize = SCREEN_HEIGHT * 2;

/// Number of CPU cycles for character/palette DMA completion IRQ (~100 us at 25 MHz).
const DMA_IRQ_DELAY_CYCLES: u64 = 2_500;
/// Number of CPU cycles for sprite list DMA busy clear (~4 us at 25 MHz).
const SPRITE_DMA_DELAY_CYCLES: u64 = 100;

/// Bitwise rotate-left helper used by the CPS-3 Feistel cipher.
#[inline(always)]
#[must_use]
pub const fn rotate_left(value: u16, n: u32) -> u16 {
    value.rotate_left(n)
}

/// CPS-3 Feistel round function (`rotxor`).
#[inline(always)]
#[must_use]
pub const fn rotxor(val: u16, xorval: u16) -> u16 {
    let res = val.wrapping_add(rotate_left(val, 2));
    rotate_left(res, 4) ^ (res & (val ^ xorval))
}

/// Computes the 32-bit CPS-3 XOR decryption mask for word-aligned `address`.
///
/// Returns `0` when `alt_encryption == 2` (unencrypted multi-boot sets).
#[inline]
#[must_use]
pub const fn cps3_mask(address: u32, key1: u32, key2: u32, alt_encryption: u8) -> u32 {
    if alt_encryption == 2 {
        return 0;
    }
    let addr = address ^ key1;
    let mut val = (addr as u16) ^ 0xFFFF;
    val = rotxor(val, key2 as u16);
    val ^= ((addr >> 16) as u16) ^ 0xFFFF;
    val = rotxor(val, (key2 >> 16) as u16);
    val ^= (addr as u16) ^ (key2 as u16);
    (val as u32) | ((val as u32) << 16)
}

/// Computes the 5-bit palette DMA fade adjustment for channel `c` and control byte `f`.
#[inline(always)]
#[must_use]
const fn get_fade(c: u32, f: u32) -> u32 {
    if (f & 0x40) != 0 {
        if (f & 0x20) != 0 {
            ((((c ^ 0x1F) * (!f & 0x1F)) >> 5) ^ 0x1F) & 0x1F
        } else {
            ((c * (f & 0x1F)) >> 5) & 0x1F
        }
    } else {
        c & 0x1F
    }
}

/// Converts a 15-bit CPS-3 BGR555 palette entry to `[R, G, B, 255]`.
///
/// CPS-3 hardware grounds the lower 3 bits of each DAC channel (no bit replication).
#[inline(always)]
#[must_use]
const fn cps3_color_to_rgba(data: u16) -> [u8; 4] {
    let r = ((data & 0x1F) as u8) << 3;
    let g = (((data >> 5) & 0x1F) as u8) << 3;
    let b = (((data >> 10) & 0x1F) as u8) << 3;
    [r, g, b, 0xFF]
}

/// Command state machine for a single Fujitsu 29F016A 2 MiB flash memory chip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
enum FlashMode {
    ReadArray = 0,
    Unlock1 = 1,
    Unlock2 = 2,
    Autoselect = 3,
    Program = 4,
    EraseSetup = 5,
    EraseUnlock1 = 6,
    EraseUnlock2 = 7,
}

impl FlashMode {
    #[inline]
    const fn from_u8(v: u8) -> Self {
        match v {
            1 => Self::Unlock1,
            2 => Self::Unlock2,
            3 => Self::Autoselect,
            4 => Self::Program,
            5 => Self::EraseSetup,
            6 => Self::EraseUnlock1,
            7 => Self::EraseUnlock2,
            _ => Self::ReadArray,
        }
    }
}

/// Action requested on the backing flash memory array after a command write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FlashWriteEffect {
    None,
    ProgramByte(usize, u8),
    EraseSector(usize),
    EraseChip,
}

/// Minimal Fujitsu MBM29F016A (2 MiB, 32 x 64 KiB sectors) flash FSM.
///
/// Stores only command state (no duplicate 2 MiB backing buffer); raw bytes
/// live directly inside the linearized `user4_raw` / `user5` arrays.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fujitsu29f016a {
    installed: bool,
    mode: FlashMode,
}

impl Fujitsu29f016a {
    /// Fujitsu manufacturer ID returned in autoselect mode.
    pub const MFG_ID: u8 = 0x04;
    /// MBM29F016A device ID returned in autoselect mode.
    pub const DEV_ID: u8 = 0xAD;
    /// Sector size in bytes (64 KiB).
    pub const SECTOR_SIZE: usize = 0x1_0000;

    /// Creates a new flash chip descriptor.
    #[must_use]
    pub const fn new(installed: bool) -> Self {
        Self { installed, mode: FlashMode::ReadArray }
    }

    /// Returns true if this chip is in fast read-array mode.
    #[inline(always)]
    #[must_use]
    pub const fn is_read_array(&self) -> bool {
        matches!(self.mode, FlashMode::ReadArray)
    }

    /// Returns true if this SIMM position is populated.
    #[inline(always)]
    #[must_use]
    pub const fn is_installed(&self) -> bool {
        self.installed
    }

    /// Resets the flash command FSM to read-array mode.
    #[inline]
    pub fn reset(&mut self) {
        self.mode = FlashMode::ReadArray;
    }

    /// Reads one byte from the flash chip given the raw array byte `raw_val`.
    #[inline]
    #[must_use]
    pub const fn read(&self, addr: usize, raw_val: u8) -> u8 {
        if !self.installed {
            return 0xFF;
        }
        match self.mode {
            FlashMode::Autoselect => match addr & 0x03 {
                0 => Self::MFG_ID,
                1 => Self::DEV_ID,
                2 => 0x00,
                _ => 0xFF,
            },
            _ => raw_val,
        }
    }

    /// Processes a command or data write to `addr` (`0..0x20_0000`).
    fn write(&mut self, addr: usize, data: u8) -> FlashWriteEffect {
        if !self.installed {
            return FlashWriteEffect::None;
        }
        let cmd_addr = addr & 0x7FF;
        match self.mode {
            FlashMode::Program => {
                self.mode = FlashMode::ReadArray;
                FlashWriteEffect::ProgramByte(addr & 0x1F_FFFF, data)
            }
            FlashMode::ReadArray | FlashMode::Autoselect => {
                if data == 0xF0 {
                    self.mode = FlashMode::ReadArray;
                } else if cmd_addr == 0x555 && data == 0xAA {
                    self.mode = FlashMode::Unlock1;
                }
                FlashWriteEffect::None
            }
            FlashMode::Unlock1 => {
                if cmd_addr == 0x2AA && data == 0x55 {
                    self.mode = FlashMode::Unlock2;
                } else {
                    self.mode = FlashMode::ReadArray;
                }
                FlashWriteEffect::None
            }
            FlashMode::Unlock2 => {
                if cmd_addr == 0x555 {
                    match data {
                        0x90 => self.mode = FlashMode::Autoselect,
                        0xA0 => self.mode = FlashMode::Program,
                        0x80 => self.mode = FlashMode::EraseSetup,
                        0xF0 => self.mode = FlashMode::ReadArray,
                        _ => self.mode = FlashMode::ReadArray,
                    }
                } else {
                    self.mode = FlashMode::ReadArray;
                }
                FlashWriteEffect::None
            }
            FlashMode::EraseSetup => {
                if cmd_addr == 0x555 && data == 0xAA {
                    self.mode = FlashMode::EraseUnlock1;
                } else {
                    self.mode = FlashMode::ReadArray;
                }
                FlashWriteEffect::None
            }
            FlashMode::EraseUnlock1 => {
                if cmd_addr == 0x2AA && data == 0x55 {
                    self.mode = FlashMode::EraseUnlock2;
                } else {
                    self.mode = FlashMode::ReadArray;
                }
                FlashWriteEffect::None
            }
            FlashMode::EraseUnlock2 => {
                self.mode = FlashMode::ReadArray;
                if data == 0x30 {
                    FlashWriteEffect::EraseSector(addr & 0x1F_0000)
                } else if cmd_addr == 0x555 && data == 0x10 {
                    FlashWriteEffect::EraseChip
                } else {
                    FlashWriteEffect::None
                }
            }
        }
    }
}

impl Stateful for Fujitsu29f016a {
    fn state(&mut self, io: &mut StateIo) {
        let mut mode = self.mode as u8;
        mode.state(io);
        if io.loading() {
            self.mode = FlashMode::from_u8(mode);
        }
    }
}

/// Single voice of the CPS-3 custom 16-channel PCM sound ASIC.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Cps3Voice {
    regs: [u32; 8],
    pos: u32,
    frac: u32,
}

impl Stateful for Cps3Voice {
    fn state(&mut self, io: &mut StateIo) {
        for r in &mut self.regs {
            r.state(io);
        }
        self.pos.state(io);
        self.frac.state(io);
    }
}

/// Capcom CPS-3 custom 16-channel 8-bit PCM sound ASIC (`cps3_a.cpp`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Cps3Sound {
    voices: [Cps3Voice; 16],
    key: u16,
}

impl Cps3Sound {
    /// Creates a silent CPS-3 sound ASIC instance.
    #[must_use]
    pub const fn new() -> Self {
        Self { voices: [Cps3Voice { regs: [0; 8], pos: 0, frac: 0 }; 16], key: 0 }
    }

    /// Resets all 16 voices and key-on flags.
    pub fn reset(&mut self) {
        self.voices = [Cps3Voice::default(); 16];
        self.key = 0;
    }

    /// Reads a 32-bit register at word offset `offset` (`0..0xC0`).
    #[inline]
    #[must_use]
    pub fn read_u32(&self, offset: usize) -> u32 {
        if offset < 0x80 {
            self.voices[offset >> 3].regs[offset & 7]
        } else if offset == 0x80 {
            u32::from(self.key) << 16
        } else {
            0
        }
    }

    /// Writes a 32-bit register at word offset `offset` (`0..0xC0`) using `mask`.
    #[inline]
    pub fn write_u32(&mut self, offset: usize, data: u32, mask: u32) {
        if offset < 0x80 {
            let reg = &mut self.voices[offset >> 3].regs[offset & 7];
            *reg = (*reg & !mask) | (data & mask);
        } else if offset == 0x80 && (mask & 0xFFFF_0000) != 0 {
            let new_key = (data >> 16) as u16;
            let rising = new_key & !self.key;
            for (i, voice) in self.voices.iter_mut().enumerate() {
                if (rising & (1 << i)) != 0 {
                    voice.frac = 0;
                    voice.pos = 0;
                }
            }
            self.key = new_key;
        }
    }

    /// Generates `count` stereo interleaved `(left, right)` samples into `out`.
    ///
    /// Speaker routing matches MAME (`cps3.cpp`): sound channel 1 (`vol_r`) maps
    /// to left speaker and channel 0 (`vol_l`) maps to right speaker.
    pub fn generate_samples(&mut self, sample_rom: &[u8], count: usize, out: &mut Vec<i16>) {
        if count == 0 {
            return;
        }
        let base_len = out.len();
        out.resize(base_len + count * 2, 0);
        if self.key == 0 || sample_rom.is_empty() {
            return;
        }

        // Accumulate into a small stack/heap-free per-sample loop over active voices.
        let rom_len = sample_rom.len();
        for j in 0..count {
            let mut acc_ch0: i32 = 0;
            let mut acc_ch1: i32 = 0;

            for i in 0..16 {
                if (self.key & (1 << i)) == 0 {
                    continue;
                }
                let v = &mut self.voices[i];
                let start = v.regs[1].rotate_left(16).wrapping_sub(0x0040_0000);
                let end = v.regs[5].rotate_left(16).wrapping_sub(0x0040_0000);
                let loop_addr =
                    ((v.regs[3] & 0xFFFF) | (v.regs[4] << 16)).wrapping_sub(0x0040_0000);
                let loop_enable = (v.regs[2] & 1) != 0;
                let step = v.regs[3] >> 16;
                let vol_l = (v.regs[7] & 0xFFFF) as i16 as i32;
                let vol_r = (v.regs[7] >> 16) as i16 as i32;

                v.pos = v.pos.wrapping_add(v.frac >> 12);
                v.frac &= 0x0FFF;

                let mut cur = start.wrapping_add(v.pos);
                if cur >= end {
                    if loop_enable {
                        v.pos = v.pos.wrapping_add(loop_addr).wrapping_sub(end);
                        cur = start.wrapping_add(v.pos);
                    } else {
                        continue;
                    }
                }

                let idx = cur as usize;
                let sample = if idx < rom_len { sample_rom[idx] as i8 as i32 } else { 0 };
                v.frac = v.frac.wrapping_add(step);

                acc_ch0 = acc_ch0.wrapping_add(sample * vol_l);
                acc_ch1 = acc_ch1.wrapping_add(sample * vol_r);
            }

            // Scale matches MAME `add_int(..., 32768 << 8)`: `acc >> 8` maps full-scale to i16.
            let left = (acc_ch1 >> 8).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
            let right = (acc_ch0 >> 8).clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16;
            out[base_len + j * 2] = left;
            out[base_len + j * 2 + 1] = right;
        }
    }
}

impl Stateful for Cps3Sound {
    fn state(&mut self, io: &mut StateIo) {
        self.key.state(io);
        for v in &mut self.voices {
            v.state(io);
        }
    }
}

/// Rectangular clipping bounds (inclusive) for PPU rendering.
#[derive(Clone, Copy, Debug)]
struct ClipRect {
    left: i32,
    right: i32,
    top: i32,
    bottom: i32,
}

impl ClipRect {
    #[inline(always)]
    const fn is_valid(self) -> bool {
        self.left <= self.right && self.top <= self.bottom
    }
}

/// Hardware bus, memory, flash, PPU, and sound state for Capcom CPS-3.
struct Cps3Hardware {
    meta: Cps3Meta,
    config: DriverConfig,

    // Immutable raw ROM images (pre-decrypted caches rebuilt from these, never serialized).
    bios_raw: Vec<u8>,
    bios_decrypted: Vec<u8>,
    user4_raw: Vec<u8>,
    decrypted_gamerom: Vec<u8>,
    user5: Vec<u8>,

    // Flash chip command state machines: SIMM1(4), SIMM2(4), SIMM3..6(8 each).
    simm_main: [[Fujitsu29f016a; 4]; 2],
    simm_gfx: [[Fujitsu29f016a; 8]; 4],
    // Per program SIMM: all four chips present and in read-array mode, so a CPU read is a
    // plain read of the image (derived, rebuilt after every flash write, reset and load).
    prog_read: [bool; 2],
    // Blocks (user4 first, then user5) changed since load, and their contents at load,
    // kept from the first change so a savestate can put a block back.
    flash_dirty: [u64; FLASH_BLOCKS / 64],
    flash_backup: Vec<Option<Box<[u8]>>>,

    // RAM and video state.
    main_ram: Vec<u8>,
    fram: Vec<u8>,
    spriteram: Vec<u32>,
    spritelist: Vec<u32>,
    colourram: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    char_ram: Vec<u8>,
    ss_ram: Vec<u8>,
    eeprom: [u32; 32],
    eeprom_bytes: [u8; 128],

    // PPU registers.
    ppu_gscroll: [u32; 8],
    ppu_gscroll_buff: [u32; 8],
    ppu_tmap_regs: [u32; 16],
    ppu_crtc_zoom: [u32; 8],
    ss_hscroll: u16,
    ss_vscroll: u16,
    ss_pal_base: u8,
    screen_width: usize,

    // Bank and DMA registers.
    cram_bank: u32,
    cram_gfxflash_bank: u32,
    current_eeprom_read: u16,
    paldma_source: u32,
    paldma_realsource: u32,
    paldma_dest: u32,
    paldma_fade: u32,
    paldma_other2: u32,
    paldma_length: u32,
    chardma_source: u32,
    chardma_other: u32,
    current_table_address: u32,
    dma_status: u16,
    spritelist_dma: u16,

    // Char DMA temporary decompression state.
    last_normal_byte: u8,
    lastb: u16,
    lastb2: u16,

    // Interrupt & scheduled DMA timer cycles.
    irq14: bool,
    irq12: bool,
    irq10: bool,
    irq6: bool,
    // The highest raised IRL of the four (derived: `refresh_irq` after every change).
    irq_lvl: u8,
    dma_irq_cycle: u64,
    spr_dma_cycle: u64,

    // Sound ASIC.
    sound: Cps3Sound,
    // WD33C93A SCSI controller and its bus.
    scsi: scsi::Cps3Scsi,

    // Latched active-low input ports.
    port_inputs: u32,
    port_extra: u32,

    // Pre-allocated PPU renderbuffer (palette index per pixel, 1024 x 448).
    renderbuffer: Vec<u32>,
}

impl Cps3Hardware {
    /// The board for `rom_set`; `simm_dumps == false` leaves a zip's SIMM dumps out, as
    /// if the SIMMs were blank (for `cabemu-dev cps3`).
    fn new_with(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
        simm_dumps: bool,
    ) -> Result<Self, String> {
        let meta = meta_for(rom_set.desc.shortname);
        let dump = |name: &str| if simm_dumps { rom_set.region(name) } else { None };

        // The boot flash holds our boot program, encrypted with the cart's keys as the flash
        // would hold it; the XOR mask is its own inverse.
        // The set's CD, in the drive at SCSI ID 1 (`cps3_disks`).
        let mut disc = match rom_set.take_disk("cdrom") {
            Some(src) => {
                Some(forge_disc::Disc::from_chd(src).map_err(|e| format!("cps3: CD: {e}"))?)
            }
            None => None,
        };
        let bios_decrypted = cps3_bios::build(cart_for(rom_set.desc, config.region));
        let mut bios_raw = vec![0u8; BIOS_SIZE];
        Self::decrypt_region_into(&bios_decrypted, &mut bios_raw, 0, meta);

        // Initialize SIMM1 & SIMM2 (program flash, 4 chips x 2 MiB per SIMM -> 16 MiB user4).
        let mut user4_raw = vec![0xFFu8; USER4_SIZE];
        let mut simm_main = [[Fujitsu29f016a::new(false); 4]; 2];
        for (slot, chips) in simm_main.iter_mut().enumerate() {
            let count = meta.simms.chips[slot] as usize;
            let mut slot_roms: [Option<&[u8]>; 4] = [None; 4];
            for (c, chip) in chips.iter_mut().enumerate() {
                if c < count {
                    *chip = Fujitsu29f016a::new(true);
                    let rname = format!("simm{}.{}", slot + 1, c);
                    slot_roms[c] = dump(&rname);
                }
            }
            if count >= 4 {
                let base = slot * 0x80_0000;
                for i in 0..0x20_0000 {
                    let dst = base + i * 4;
                    user4_raw[dst] = slot_roms[0].and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                    user4_raw[dst + 1] =
                        slot_roms[1].and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                    user4_raw[dst + 2] =
                        slot_roms[2].and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                    user4_raw[dst + 3] =
                        slot_roms[3].and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                }
            }
        }

        let mut decrypted_gamerom = vec![0u8; USER4_SIZE];
        Self::decrypt_region_into(&user4_raw, &mut decrypted_gamerom, 0x0600_0000, meta);

        // Initialize SIMM3..SIMM6 (graphics & audio flash, up to 8 chips x 2 MiB per SIMM -> 64 MiB user5).
        let mut user5 = vec![0xFFu8; USER5_SIZE];
        let mut simm_gfx = [[Fujitsu29f016a::new(false); 8]; 4];
        for (gslot, chips) in simm_gfx.iter_mut().enumerate() {
            let simm_num = gslot + 3;
            let count = meta.simms.chips[gslot + 2] as usize;
            let mut slot_roms: [Option<&[u8]>; 8] = [None; 8];
            for (c, chip) in chips.iter_mut().enumerate() {
                if c < count {
                    *chip = Fujitsu29f016a::new(true);
                    let rname = format!("simm{simm_num}.{c}");
                    slot_roms[c] = dump(&rname);
                }
            }
            let pairs = count / 2;
            for pair in 0..pairs {
                let f0 = slot_roms[pair * 2];
                let f1 = slot_roms[pair * 2 + 1];
                let dst_base = (gslot * 4 + pair) * 0x40_0000;
                for i in (0..0x20_0000).step_by(2) {
                    let b00 = f0.and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                    let b01 = f0.and_then(|r| r.get(i + 1).copied()).unwrap_or(0xFF);
                    let b10 = f1.and_then(|r| r.get(i).copied()).unwrap_or(0xFF);
                    let b11 = f1.and_then(|r| r.get(i + 1).copied()).unwrap_or(0xFF);
                    let dst = dst_base + i * 2;
                    user5[dst] = b10;
                    user5[dst + 1] = b00;
                    user5[dst + 2] = b11;
                    user5[dst + 3] = b01;
                }
            }
        }

        // A CD set with blank program SIMMs and its CD: our boot program's install, done
        // here at load (`cps3_bios::install_from_cd`).
        if meta.is_cd_set
            && user4_raw[..4] == [0xFF; 4]
            && let Some(d) = disc.as_mut()
        {
            cps3_bios::install_from_cd(d, &meta.simms.chips, &mut user4_raw, &mut user5)?;
            Self::decrypt_region_into(&user4_raw, &mut decrypted_gamerom, 0x0600_0000, meta);
        }

        let mut spritelist = vec![0u32; SPRITE_RAM_WORDS];
        spritelist[0] = 0x8000_0000;

        let mut hw = Self {
            meta,
            config: *config,
            bios_raw,
            bios_decrypted,
            user4_raw,
            decrypted_gamerom,
            user5,
            simm_main,
            simm_gfx,
            prog_read: [false; 2],
            flash_dirty: [0; FLASH_BLOCKS / 64],
            flash_backup: vec![None; FLASH_BLOCKS],
            main_ram: vec![0u8; MAIN_RAM_SIZE],
            fram: vec![0u8; FRAM_SIZE],
            spriteram: vec![0u32; SPRITE_RAM_WORDS],
            spritelist,
            colourram: vec![0u16; CRAM_ENTRIES],
            palette_rgba: vec![[0, 0, 0, 0xFF]; CRAM_ENTRIES],
            char_ram: vec![0u8; CHAR_RAM_SIZE],
            ss_ram: vec![0u8; SS_RAM_SIZE],
            eeprom: [0u32; 32],
            eeprom_bytes: [0u8; 128],
            ppu_gscroll: [0; 8],
            ppu_gscroll_buff: [0; 8],
            ppu_tmap_regs: [0; 16],
            ppu_crtc_zoom: [0; 8],
            ss_hscroll: 0,
            ss_vscroll: 0,
            ss_pal_base: 0,
            screen_width: DEFAULT_WIDTH,
            cram_bank: 0,
            cram_gfxflash_bank: 0,
            current_eeprom_read: 0,
            paldma_source: 0,
            paldma_realsource: 0,
            paldma_dest: 0,
            paldma_fade: 0,
            paldma_other2: 0,
            paldma_length: 0,
            chardma_source: 0,
            chardma_other: 0,
            current_table_address: u32::MAX,
            dma_status: 0,
            spritelist_dma: 0,
            last_normal_byte: 0,
            lastb: 0xFFFE,
            lastb2: 0xFFFF,
            irq14: false,
            irq12: false,
            irq10: false,
            irq6: false,
            irq_lvl: 0,
            dma_irq_cycle: u64::MAX,
            spr_dma_cycle: u64::MAX,
            sound: Cps3Sound::new(),
            scsi: scsi::Cps3Scsi::new(disc),
            port_inputs: 0xFFFF_FFFF,
            port_extra: 0xFFFF_FFFF,
            renderbuffer: vec![0u32; RB_WIDTH * RB_HEIGHT],
        };
        hw.refresh_prog_read();
        Ok(hw)
    }

    fn decrypt_region_into(src: &[u8], dst: &mut [u8], base_addr: u32, meta: Cps3Meta) {
        for (idx, (s, d)) in
            src.as_chunks::<4>().0.iter().zip(dst.as_chunks_mut::<4>().0.iter_mut()).enumerate()
        {
            let word = u32::from_be_bytes(*s);
            let addr = base_addr.wrapping_add((idx as u32) * 4);
            let dec = word ^ cps3_mask(addr, meta.key1, meta.key2, meta.alt_encryption);
            *d = dec.to_be_bytes();
        }
    }

    fn rebuild_decrypted_caches(&mut self) {
        Self::decrypt_region_into(&self.bios_raw, &mut self.bios_decrypted, 0, self.meta);
        Self::decrypt_region_into(
            &self.user4_raw,
            &mut self.decrypted_gamerom,
            0x0600_0000,
            self.meta,
        );
    }

    fn rebuild_palette(&mut self) {
        for (dst, &raw) in self.palette_rgba.iter_mut().zip(self.colourram.iter()) {
            *dst = cps3_color_to_rgba(raw);
        }
    }

    fn sync_eeprom_bytes(&mut self) {
        for (i, &w) in self.eeprom.iter().enumerate() {
            self.eeprom_bytes[i * 4..i * 4 + 4].copy_from_slice(&w.to_be_bytes());
        }
    }

    fn reset_volatile(&mut self) {
        self.main_ram.fill(0);
        self.fram.fill(0);
        self.spriteram.fill(0);
        self.spritelist.fill(0);
        self.spritelist[0] = 0x8000_0000;
        self.colourram.fill(0);
        self.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.char_ram.fill(0);
        self.ss_ram.fill(0);
        self.ppu_gscroll = [0; 8];
        self.ppu_gscroll_buff = [0; 8];
        self.ppu_tmap_regs = [0; 16];
        self.ppu_crtc_zoom = [0; 8];
        self.ss_hscroll = 0;
        self.ss_vscroll = 0;
        self.ss_pal_base = 0;
        self.screen_width = DEFAULT_WIDTH;
        self.cram_bank = 0;
        self.cram_gfxflash_bank = 0;
        self.current_eeprom_read = 0;
        self.paldma_source = 0;
        self.paldma_realsource = 0;
        self.paldma_dest = 0;
        self.paldma_fade = 0;
        self.paldma_other2 = 0;
        self.paldma_length = 0;
        self.chardma_source = 0;
        self.chardma_other = 0;
        self.current_table_address = u32::MAX;
        self.dma_status = 0;
        self.spritelist_dma = 0;
        self.last_normal_byte = 0;
        self.lastb = 0xFFFE;
        self.lastb2 = 0xFFFF;
        self.irq14 = false;
        self.irq12 = false;
        self.irq10 = false;
        self.irq6 = false;
        self.irq_lvl = 0;
        self.dma_irq_cycle = u64::MAX;
        self.spr_dma_cycle = u64::MAX;
        self.sound.reset();
        self.scsi.reset();
        for slot in &mut self.simm_main {
            for chip in slot {
                chip.reset();
            }
        }
        for slot in &mut self.simm_gfx {
            for chip in slot {
                chip.reset();
            }
        }
        self.renderbuffer.fill(0);
        self.refresh_prog_read();
    }

    fn latch_inputs(&mut self, input: &FrameInput) {
        let p1 = effective_pad(input, 0);
        let p2 = effective_pad(input, 1);

        let mut inputs: u32 = 0xFFFF_FFFF;
        if p1.has(ArcadePad::UP) {
            inputs &= !(1 << 0);
        }
        if p1.has(ArcadePad::DOWN) {
            inputs &= !(1 << 1);
        }
        if p1.has(ArcadePad::LEFT) {
            inputs &= !(1 << 2);
        }
        if p1.has(ArcadePad::RIGHT) {
            inputs &= !(1 << 3);
        }
        if p1.has(ArcadePad::BTN1) {
            inputs &= !(1 << 4);
        }
        if p1.has(ArcadePad::BTN2) {
            inputs &= !(1 << 5);
        }
        if p1.has(ArcadePad::BTN3) {
            inputs &= !(1 << 6);
        }

        if p2.has(ArcadePad::UP) {
            inputs &= !(1 << 8);
        }
        if p2.has(ArcadePad::DOWN) {
            inputs &= !(1 << 9);
        }
        if p2.has(ArcadePad::LEFT) {
            inputs &= !(1 << 10);
        }
        if p2.has(ArcadePad::RIGHT) {
            inputs &= !(1 << 11);
        }
        if p2.has(ArcadePad::BTN1) {
            inputs &= !(1 << 12);
        }
        if p2.has(ArcadePad::BTN2) {
            inputs &= !(1 << 13);
        }
        if p2.has(ArcadePad::BTN3) {
            inputs &= !(1 << 14);
        }

        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            inputs &= !(1 << 16);
        }
        if p1.has(ArcadePad::TEST) || p2.has(ArcadePad::TEST) || input.service_active {
            inputs &= !(1 << 17);
        }
        if p1.has(ArcadePad::COIN) {
            inputs &= !(1 << 24);
        }
        if p2.has(ArcadePad::COIN) {
            inputs &= !(1 << 25);
        }
        if p2.has(ArcadePad::BTN6) {
            inputs &= !(1 << 26);
        }
        if p1.has(ArcadePad::START) {
            inputs &= !(1 << 28);
        }
        if p2.has(ArcadePad::START) {
            inputs &= !(1 << 29);
        }

        let mut extra: u32 = 0xFFFF_FFFF;
        if p1.has(ArcadePad::BTN6) {
            extra &= !(1 << 17);
        }
        if p1.has(ArcadePad::BTN5) {
            extra &= !(1 << 18);
        }
        if p1.has(ArcadePad::BTN4) {
            extra &= !(1 << 19);
        }
        if p2.has(ArcadePad::BTN4) {
            extra &= !(1 << 20);
        }
        if p2.has(ArcadePad::BTN5) {
            extra &= !(1 << 21);
        }

        self.port_inputs = inputs;
        self.port_extra = extra;
    }

    #[inline]
    fn next_timer_cycle(&self) -> u64 {
        self.dma_irq_cycle.min(self.spr_dma_cycle)
    }

    #[inline]
    fn check_timers(&mut self, now: u64) {
        if now >= self.spr_dma_cycle {
            self.spr_dma_cycle = u64::MAX;
            self.dma_status &= !1;
        }
        if now >= self.dma_irq_cycle {
            self.dma_irq_cycle = u64::MAX;
            self.dma_status &= !6;
            self.irq10 = true;
            self.refresh_irq();
        }
    }

    #[inline]
    fn set_colour(&mut self, colournum: usize, mut data: u16, fadeval: u32) {
        let mut r = u32::from(data & 0x1F);
        let mut g = u32::from((data >> 5) & 0x1F);
        let mut b = u32::from((data >> 10) & 0x1F);

        if (fadeval & 0x4040_0040) != 0 {
            r = get_fade(r, (fadeval >> 24) & 0x7F);
            g = get_fade(g, (fadeval >> 16) & 0x7F);
            b = get_fade(b, fadeval & 0x7F);
            data = (data & 0x8000) | (r as u16) | ((g as u16) << 5) | ((b as u16) << 10);
        }

        let idx = colournum & 0x1_FFFF;
        self.colourram[idx] = data;
        self.palette_rgba[idx] = cps3_color_to_rgba(data);
    }

    // -------------------------------------------------------------------------
    // Flash SIMM read/write helpers
    // -------------------------------------------------------------------------

    #[inline]
    fn flash_main_all_read_array(&self, slot: usize) -> bool {
        let s = &self.simm_main[slot];
        s[0].is_installed()
            && s[1].is_installed()
            && s[2].is_installed()
            && s[3].is_installed()
            && s[0].is_read_array()
            && s[1].is_read_array()
            && s[2].is_read_array()
            && s[3].is_read_array()
    }

    #[inline]
    fn flash_main_read_raw_u32(&self, slot: usize, word_off: usize) -> u32 {
        let byte_off = slot * 0x80_0000 + word_off * 4;
        if self.flash_main_all_read_array(slot) {
            return u32::from_be_bytes([
                self.user4_raw[byte_off],
                self.user4_raw[byte_off + 1],
                self.user4_raw[byte_off + 2],
                self.user4_raw[byte_off + 3],
            ]);
        }
        let s = &self.simm_main[slot];
        if !s[0].is_installed()
            || !s[1].is_installed()
            || !s[2].is_installed()
            || !s[3].is_installed()
        {
            return 0xFFFF_FFFF;
        }
        let b0 = s[0].read(word_off, self.user4_raw[byte_off]);
        let b1 = s[1].read(word_off, self.user4_raw[byte_off + 1]);
        let b2 = s[2].read(word_off, self.user4_raw[byte_off + 2]);
        let b3 = s[3].read(word_off, self.user4_raw[byte_off + 3]);
        u32::from_be_bytes([b0, b1, b2, b3])
    }

    #[inline]
    fn flash_main_read_u32(&self, slot: usize, word_off: usize) -> u32 {
        let byte_off = slot * 0x80_0000 + word_off * 4;
        if self.flash_main_all_read_array(slot) {
            let src = if self.meta.alt_encryption == 0 {
                &self.decrypted_gamerom
            } else {
                &self.user4_raw
            };
            return u32::from_be_bytes([
                src[byte_off],
                src[byte_off + 1],
                src[byte_off + 2],
                src[byte_off + 3],
            ]);
        }
        let raw = self.flash_main_read_raw_u32(slot, word_off);
        if self.meta.alt_encryption != 0 {
            raw
        } else {
            let addr = 0x0600_0000u32.wrapping_add(byte_off as u32);
            raw ^ cps3_mask(addr, self.meta.key1, self.meta.key2, self.meta.alt_encryption)
        }
    }

    /// The linear image (user4 or user5) and offset of flash block `b`.
    fn flash_block_mut(&mut self, b: usize) -> &mut [u8] {
        if b < USER4_BLOCKS {
            &mut self.user4_raw[b * FLASH_BLOCK..(b + 1) * FLASH_BLOCK]
        } else {
            let o = (b - USER4_BLOCKS) * FLASH_BLOCK;
            &mut self.user5[o..o + FLASH_BLOCK]
        }
    }

    /// Notes that bytes `lo..hi` of user4 (`user5 == false`) or user5 are about to change.
    #[cold]
    fn touch_flash(&mut self, user5: bool, lo: usize, hi: usize) {
        let first = if user5 { USER4_BLOCKS } else { 0 };
        for b in (first + lo / FLASH_BLOCK)..=(first + (hi.max(lo + 1) - 1) / FLASH_BLOCK) {
            if self.flash_dirty[b / 64] & (1 << (b % 64)) == 0 {
                self.flash_dirty[b / 64] |= 1 << (b % 64);
                if self.flash_backup[b].is_none() {
                    self.flash_backup[b] =
                        Some(self.flash_block_mut(b).to_vec().into_boxed_slice());
                }
            }
        }
    }

    /// Flash in a savestate: the blocks changed since load, with their bytes. Loading puts
    /// every other changed block back as it was at load.
    fn flash_state(&mut self, io: &mut StateIo) {
        let mut dirty = self.flash_dirty;
        for w in &mut dirty {
            w.state(io);
        }
        for b in 0..FLASH_BLOCKS {
            let in_state = dirty[b / 64] & (1 << (b % 64)) != 0;
            let here = self.flash_dirty[b / 64] & (1 << (b % 64)) != 0;
            if in_state {
                if io.loading() && !here {
                    let first = if b < USER4_BLOCKS { 0 } else { USER4_BLOCKS };
                    let off = (b - first) * FLASH_BLOCK;
                    self.touch_flash(first != 0, off, off + FLASH_BLOCK);
                }
                io.bytes(self.flash_block_mut(b));
            } else if io.loading() && here {
                if let Some(orig) = self.flash_backup[b].take() {
                    self.flash_block_mut(b).copy_from_slice(&orig);
                    self.flash_backup[b] = Some(orig);
                }
                self.flash_dirty[b / 64] &= !(1 << (b % 64));
            }
        }
    }

    /// IRL 14, 12, 10, 6 by priority (MAME 0.289 `cps3.cpp` raises them on the SH-2's IRL).
    fn refresh_irq(&mut self) {
        self.irq_lvl = if self.irq14 {
            14
        } else if self.irq12 {
            12
        } else if self.irq10 {
            10
        } else if self.irq6 {
            6
        } else {
            0
        };
    }

    fn refresh_prog_read(&mut self) {
        self.prog_read = [self.flash_main_all_read_array(0), self.flash_main_all_read_array(1)];
    }

    /// A data read of program SIMM flash in read-array mode: the decrypted image (or the
    /// raw one where the set decrypts only opcodes), as `flash_main_read_u32` gives it.
    #[inline(always)]
    fn prog_image(&self) -> &[u8] {
        if self.meta.alt_encryption == 0 { &self.decrypted_gamerom } else { &self.user4_raw }
    }

    fn flash_main_write_u32(&mut self, slot: usize, word_off: usize, data: u32, mask: u32) {
        self.flash_main_write_u32_inner(slot, word_off, data, mask);
        self.refresh_prog_read();
    }

    fn flash_main_write_u32_inner(&mut self, slot: usize, word_off: usize, data: u32, mask: u32) {
        let s = &self.simm_main[slot];
        if !s[0].is_installed()
            || !s[1].is_installed()
            || !s[2].is_installed()
            || !s[3].is_installed()
        {
            return;
        }
        let shifts = [24u32, 16, 8, 0];
        let mut touched_words: Option<(usize, usize)> = None;
        for (c, &shift) in shifts.iter().enumerate() {
            if ((mask >> shift) & 0xFF) == 0 {
                continue;
            }
            let cmd = ((data >> shift) & 0xFF) as u8;
            let effect = self.simm_main[slot][c].write(word_off, cmd);
            let base = slot * 0x80_0000;
            match effect {
                FlashWriteEffect::None => {}
                FlashWriteEffect::ProgramByte(a, v) => {
                    let idx = base + a * 4 + c;
                    self.touch_flash(false, idx, idx + 1);
                    self.user4_raw[idx] &= v;
                    touched_words = Some(match touched_words {
                        Some((lo, hi)) => (lo.min(a), hi.max(a + 1)),
                        None => (a, a + 1),
                    });
                }
                FlashWriteEffect::EraseSector(sec) => {
                    let end = (sec + Fujitsu29f016a::SECTOR_SIZE).min(0x20_0000);
                    self.touch_flash(false, base + sec * 4, base + end * 4);
                    for a in sec..end {
                        self.user4_raw[base + a * 4 + c] = 0xFF;
                    }
                    touched_words = Some(match touched_words {
                        Some((lo, hi)) => (lo.min(sec), hi.max(end)),
                        None => (sec, end),
                    });
                }
                FlashWriteEffect::EraseChip => {
                    self.touch_flash(false, base, base + 0x80_0000);
                    for a in 0..0x20_0000 {
                        self.user4_raw[base + a * 4 + c] = 0xFF;
                    }
                    touched_words = Some((0, 0x20_0000));
                }
            }
        }
        if let Some((lo, hi)) = touched_words {
            let base = slot * 0x80_0000;
            for a in lo..hi {
                let off = base + a * 4;
                let w = u32::from_be_bytes([
                    self.user4_raw[off],
                    self.user4_raw[off + 1],
                    self.user4_raw[off + 2],
                    self.user4_raw[off + 3],
                ]);
                let addr = 0x0600_0000u32.wrapping_add(off as u32);
                let dec =
                    w ^ cps3_mask(addr, self.meta.key1, self.meta.key2, self.meta.alt_encryption);
                self.decrypted_gamerom[off..off + 4].copy_from_slice(&dec.to_be_bytes());
            }
        }
    }

    #[inline]
    fn gfx_flash_indices(&self, word_off: usize) -> Option<(usize, usize, usize, usize)> {
        let bank = self.cram_gfxflash_bank as usize;
        let gslot = bank / 8;
        if gslot >= 4 {
            return None;
        }
        let chip0_idx = (bank % 8) & !1;
        let chip1_idx = chip0_idx | 1;
        let chip_off = if (bank & 1) != 0 { word_off + (0x20_0000 / 4) } else { word_off };
        let chip_byte = (chip_off << 1) & 0x1F_FFFE;
        Some((gslot, chip0_idx, chip1_idx, chip_byte))
    }

    #[inline]
    fn user5_offset(gslot: usize, pair: usize, chip_byte: usize, is_chip0: bool) -> usize {
        let dst_base = (gslot * 4 + pair) * 0x40_0000;
        dst_base + (chip_byte & !1) * 2 + (chip_byte & 1) * 2 + usize::from(is_chip0)
    }

    fn gfx_flash_read_u32(&self, word_off: usize) -> u32 {
        let Some((gslot, c0, c1, chip_byte)) = self.gfx_flash_indices(word_off) else {
            return 0xFFFF_FFFF;
        };
        let chip0 = self.simm_gfx[gslot][c0];
        let chip1 = self.simm_gfx[gslot][c1];
        if !chip0.is_installed() || !chip1.is_installed() {
            return 0xFFFF_FFFF;
        }
        let pair = c0 / 2;
        let raw00 = self.user5[Self::user5_offset(gslot, pair, chip_byte, true)];
        let raw10 = self.user5[Self::user5_offset(gslot, pair, chip_byte, false)];
        let raw01 = self.user5[Self::user5_offset(gslot, pair, chip_byte + 1, true)];
        let raw11 = self.user5[Self::user5_offset(gslot, pair, chip_byte + 1, false)];
        let b0 = chip0.read(chip_byte, raw00);
        let b1 = chip1.read(chip_byte, raw10);
        let b2 = chip0.read(chip_byte + 1, raw01);
        let b3 = chip1.read(chip_byte + 1, raw11);
        u32::from_be_bytes([b0, b1, b2, b3])
    }

    fn gfx_flash_write_u32(&mut self, word_off: usize, data: u32, mask: u32) {
        let Some((gslot, c0, c1, chip_byte)) = self.gfx_flash_indices(word_off) else {
            return;
        };
        if !self.simm_gfx[gslot][c0].is_installed() || !self.simm_gfx[gslot][c1].is_installed() {
            return;
        }
        let pair = c0 / 2;
        let ops = [
            (24u32, c0, true, chip_byte),
            (16, c1, false, chip_byte),
            (8, c0, true, chip_byte + 1),
            (0, c1, false, chip_byte + 1),
        ];
        for (shift, cidx, is_c0, addr) in ops {
            if ((mask >> shift) & 0xFF) == 0 {
                continue;
            }
            let cmd = ((data >> shift) & 0xFF) as u8;
            match self.simm_gfx[gslot][cidx].write(addr, cmd) {
                FlashWriteEffect::None => {}
                FlashWriteEffect::ProgramByte(a, v) => {
                    let u5 = Self::user5_offset(gslot, pair, a, is_c0);
                    self.touch_flash(true, u5, u5 + 1);
                    self.user5[u5] &= v;
                }
                FlashWriteEffect::EraseSector(sec) => {
                    let end = (sec + Fujitsu29f016a::SECTOR_SIZE).min(0x20_0000);
                    let dst = (gslot * 4 + pair) * 0x40_0000;
                    self.touch_flash(true, dst + sec * 2, dst + end * 2);
                    for a in sec..end {
                        let u5 = Self::user5_offset(gslot, pair, a, is_c0);
                        self.user5[u5] = 0xFF;
                    }
                }
                FlashWriteEffect::EraseChip => {
                    let dst = (gslot * 4 + pair) * 0x40_0000;
                    self.touch_flash(true, dst, dst + 0x40_0000);
                    for a in 0..0x20_0000 {
                        let u5 = Self::user5_offset(gslot, pair, a, is_c0);
                        self.user5[u5] = 0xFF;
                    }
                }
            }
        }
    }

    // -------------------------------------------------------------------------
    // Character, Palette, and Sprite List DMAs
    // -------------------------------------------------------------------------

    #[inline(always)]
    fn user5_dma_byte(&self, addr: u32) -> u8 {
        let idx = (addr ^ 1) as usize;
        if idx < self.user5.len() { self.user5[idx] } else { 0 }
    }

    fn process_byte_6bpp(&mut self, real_byte: u8, destination: u32, max_length: i32) -> i32 {
        let dest_base = destination & 0x7F_FFFF;
        if (real_byte & 0x40) != 0 {
            let mut rle = i32::from(real_byte & 0x3F) + 1;
            let mut transferred = 0i32;
            let mut rem = max_length;
            let fill_val = self.last_normal_byte & 0x3F;
            while rle > 0 {
                let dst = (dest_base.wrapping_add(transferred as u32) & 0x7F_FFFF) as usize;
                self.char_ram[dst] = fill_val;
                transferred += 1;
                rle -= 1;
                rem -= 1;
                if dest_base.wrapping_add(transferred as u32) > 0x7F_FFFF {
                    return rem;
                }
            }
            transferred
        } else {
            self.char_ram[dest_base as usize] = real_byte;
            self.last_normal_byte = real_byte;
            1
        }
    }

    fn do_char_dma_6bpp(
        &mut self,
        mut real_source: u32,
        mut real_destination: u32,
        real_length: u32,
    ) {
        self.last_normal_byte = 0;
        let mut length_remaining = real_length as i32;
        while length_remaining > 0 {
            let current_byte = self.user5_dma_byte(real_source);
            real_source = real_source.wrapping_add(1);

            if (current_byte & 0x80) != 0 {
                let idx = u32::from(current_byte & 0x7F);
                let b0 = self.user5_dma_byte(self.current_table_address.wrapping_add(idx * 2));
                let taken0 = self.process_byte_6bpp(b0, real_destination, length_remaining);
                length_remaining -= taken0;
                real_destination = real_destination.wrapping_add(taken0 as u32);
                if real_destination > 0x7F_FFFF || length_remaining <= 0 {
                    return;
                }

                let b1 = self.user5_dma_byte(self.current_table_address.wrapping_add(idx * 2 + 1));
                let taken1 = self.process_byte_6bpp(b1, real_destination, length_remaining);
                length_remaining -= taken1;
                real_destination = real_destination.wrapping_add(taken1 as u32);
                if real_destination > 0x7F_FFFF || length_remaining <= 0 {
                    return;
                }
            } else {
                let taken =
                    self.process_byte_6bpp(current_byte, real_destination, length_remaining);
                length_remaining -= taken;
                real_destination = real_destination.wrapping_add(taken as u32);
                if real_destination > 0x7F_FFFF || length_remaining <= 0 {
                    return;
                }
            }
        }
    }

    fn process_byte_8bpp(&mut self, b: u8, mut dst_offset: u32) -> u32 {
        if self.lastb == self.lastb2 {
            let rle = (u32::from(b) + 1) & 0xFF;
            let fill_val = self.lastb as u8;
            for _ in 0..rle {
                self.char_ram[(dst_offset & 0x7F_FFFF) as usize] = fill_val;
                dst_offset = dst_offset.wrapping_add(1);
            }
            self.lastb2 = 0xFFFF;
            rle
        } else {
            self.lastb2 = self.lastb;
            self.lastb = u16::from(b);
            self.char_ram[(dst_offset & 0x7F_FFFF) as usize] = b;
            1
        }
    }

    fn do_char_dma_8bpp(&mut self, mut src: u32, real_dest: u32, real_length: u32) {
        let start = real_dest;
        let mut ds = real_dest;
        self.lastb = 0xFFFE;
        self.lastb2 = 0xFFFF;

        loop {
            let mut ctrl = self.user5_dma_byte(src);
            src = src.wrapping_add(1);
            for _ in 0..8 {
                let p = self.user5_dma_byte(src);
                if (ctrl & 0x80) != 0 {
                    let idx = u32::from(p & 0x7F);
                    let b0 = self.user5_dma_byte(self.current_table_address.wrapping_add(idx * 2));
                    ds = ds.wrapping_add(self.process_byte_8bpp(b0, ds));
                    let b1 =
                        self.user5_dma_byte(self.current_table_address.wrapping_add(idx * 2 + 1));
                    ds = ds.wrapping_add(self.process_byte_8bpp(b1, ds));
                } else {
                    ds = ds.wrapping_add(self.process_byte_8bpp(p, ds));
                }
                src = src.wrapping_add(1);
                ctrl <<= 1;
                if ds.wrapping_sub(start) >= real_length {
                    return;
                }
            }
        }
    }

    fn read_char_ram_u32(&self, word_idx: usize) -> u32 {
        let off = (word_idx * 4) & (CHAR_RAM_SIZE - 4);
        u32::from_be_bytes([
            self.char_ram[off],
            self.char_ram[off + 1],
            self.char_ram[off + 2],
            self.char_ram[off + 3],
        ])
    }

    fn process_character_dma(&mut self, address: u32, at: u64) {
        for i in (0..0x1000usize).step_by(3) {
            let base = (address as usize).wrapping_add(i);
            let dat1 = self.read_char_ram_u32(base);
            let dat2 = self.read_char_ram_u32(base + 1);
            let dat3 = self.read_char_ram_u32(base + 2);

            if (dat1 & 0x0100_0000) != 0 {
                break;
            }

            let dma_command = (dat1 >> 21) & 7;
            let real_length = ((dat1 & 0x001F_FFFF) + 1) << 3;
            let real_destination = dat2 << 3;
            let real_source = (dat3 << 1).wrapping_sub(0x0040_0000);

            match dma_command {
                4 => self.current_table_address = real_source,
                2 => self.do_char_dma_6bpp(real_source, real_destination, real_length),
                3 => self.do_char_dma_8bpp(real_source, real_destination, real_length),
                0 => {
                    let mut s = real_source;
                    let mut d = real_destination;
                    for _ in 0..real_length {
                        let b = self.user5_dma_byte(s);
                        self.char_ram[(d & 0x7F_FFFF) as usize] = b;
                        s = s.wrapping_add(1);
                        d = d.wrapping_add(1);
                    }
                }
                _ => {}
            }
        }
        self.dma_status |= 2;
        self.dma_irq_cycle = at.saturating_add(DMA_IRQ_DELAY_CYCLES);
    }

    fn write_character_dma(&mut self, offset: usize, data: u32, mask: u32, at: u64) {
        if offset == 0 {
            if (mask & 0x0000_00FF) != 0 {
                self.chardma_source = data & 0x0000_FFFF;
            }
        } else if offset == 1 {
            self.chardma_other = (self.chardma_other & !mask) | (data & mask);
            if (mask & 0xFF00_0000) != 0 && ((data >> 16) & 0x0040) != 0 {
                let list_address = self.chardma_source | (self.chardma_other & 0x003F_0000);
                self.process_character_dma(list_address, at);
            }
        }
    }

    fn write_palette_dma(&mut self, offset: usize, data: u32, mask: u32, at: u64) {
        match offset {
            0 => {
                self.paldma_source = (self.paldma_source & !mask) | (data & mask);
                self.paldma_realsource = (self.paldma_source << 1).wrapping_sub(0x0040_0000);
            }
            1 => {
                self.paldma_dest = (self.paldma_dest & !mask) | (data & mask);
            }
            2 => {
                self.paldma_fade = (self.paldma_fade & !mask) | (data & mask);
            }
            3 => {
                self.paldma_other2 = (self.paldma_other2 & !mask) | (data & mask);
                if (mask & 0xFF00_0000) != 0 {
                    self.paldma_length = (data >> 16) & 0xFFFF;
                }
                if (mask & 0x0000_00FF) != 0 && (data & 0x0002) != 0 {
                    let dmalen = self.paldma_length | ((data & 1) << 16);
                    let src_word_base = self.paldma_realsource >> 1;
                    let fade = self.paldma_fade;
                    for i in 0..dmalen {
                        let widx = (src_word_base.wrapping_add(i) ^ 1) as usize;
                        let boff = widx * 2;
                        let coldata = if boff + 1 < self.user5.len() {
                            u16::from_le_bytes([self.user5[boff], self.user5[boff + 1]])
                        } else {
                            0
                        };
                        let dst = (self.paldma_dest.wrapping_add(i) ^ 1) as usize;
                        self.set_colour(dst, coldata, fade);
                    }
                    self.dma_status |= 4;
                    self.dma_irq_cycle = at.saturating_add(DMA_IRQ_DELAY_CYCLES);
                }
            }
            _ => {}
        }
    }

    fn write_sprite_dma(&mut self, data: u16, mask: u16, at: u64) {
        let prev = self.spritelist_dma;
        self.spritelist_dma = (self.spritelist_dma & !mask) | (data & mask);
        if (self.dma_status & 1) == 0 && (self.spritelist_dma & 9) == 8 && (prev & 9) == 9 {
            for i in (0..(0x2000 / 4)).step_by(4) {
                self.spritelist[i..i + 4].copy_from_slice(&self.spriteram[i..i + 4]);
                let dat = self.spriteram[i];
                if (dat & 0x8000_0000) != 0 {
                    break;
                }
                let offs = ((dat & 0x0000_7FFF) << 2) as usize;
                let length = ((dat & 0x01FF_0000) >> 16) as usize;
                let end = (offs + length * 4).min(SPRITE_RAM_WORDS);
                if offs < end {
                    self.spritelist[offs..end].copy_from_slice(&self.spriteram[offs..end]);
                }
            }
            self.ppu_gscroll_buff = self.ppu_gscroll;
            self.dma_status |= 1;
            self.spr_dma_cycle = at.saturating_add(SPRITE_DMA_DELAY_CYCLES);
        }
    }

    // -------------------------------------------------------------------------
    // Memory-mapped 32-bit I/O dispatch
    // -------------------------------------------------------------------------

    /// Byte reads past main RAM and the program SIMMs.
    #[cold]
    #[inline(never)]
    fn read_u8_slow(&mut self, a: u32) -> u8 {
        if a < BIOS_SIZE as u32 {
            return self.bios_decrypted[a as usize];
        }
        let shift = (3 - (a & 3)) * 8;
        ((self.read_mmio_u32(a, 0xFFu32 << shift) >> shift) & 0xFF) as u8
    }

    /// Halfword reads past main RAM and the program SIMMs.
    #[inline(never)]
    fn read_u16_slow(&mut self, a: u32) -> u16 {
        if a < BIOS_SIZE as u32 {
            let off = a as usize;
            return u16::from_be_bytes([self.bios_decrypted[off], self.bios_decrypted[off + 1]]);
        }
        let shift = if (a & 2) == 0 { 16 } else { 0 };
        ((self.read_mmio_u32(a, 0xFFFFu32 << shift) >> shift) & 0xFFFF) as u16
    }

    /// Longword reads past main RAM and the program SIMMs.
    #[inline(never)]
    fn read_u32_slow(&mut self, a: u32) -> u32 {
        if a < BIOS_SIZE as u32 {
            let off = a as usize;
            return u32::from_be_bytes([
                self.bios_decrypted[off],
                self.bios_decrypted[off + 1],
                self.bios_decrypted[off + 2],
                self.bios_decrypted[off + 3],
            ]);
        }
        if (0x0400_0000..0x0408_0000).contains(&a) {
            return self.spriteram[((a - 0x0400_0000) >> 2) as usize];
        }
        self.read_mmio_u32(a, 0xFFFF_FFFF)
    }

    fn read_mmio_u32(&mut self, addr: u32, mask: u32) -> u32 {
        let a = addr & !3;
        match a {
            0x0000_0000..=0x0007_FFFF => {
                let off = a as usize;
                u32::from_be_bytes([
                    self.bios_decrypted[off],
                    self.bios_decrypted[off + 1],
                    self.bios_decrypted[off + 2],
                    self.bios_decrypted[off + 3],
                ])
            }
            0x0200_0000..=0x0207_FFFF => {
                let off = (a - 0x0200_0000) as usize;
                u32::from_be_bytes([
                    self.main_ram[off],
                    self.main_ram[off + 1],
                    self.main_ram[off + 2],
                    self.main_ram[off + 3],
                ])
            }
            0x0300_0000..=0x0300_03FF => {
                let off = (a - 0x0300_0000) as usize;
                u32::from_be_bytes([
                    self.fram[off],
                    self.fram[off + 1],
                    self.fram[off + 2],
                    self.fram[off + 3],
                ])
            }
            0x0400_0000..=0x0407_FFFF => self.spriteram[((a - 0x0400_0000) >> 2) as usize],
            0x0408_0000..=0x040B_FFFF => {
                let idx = ((a - 0x0408_0000) >> 1) as usize;
                (u32::from(self.colourram[idx]) << 16) | u32::from(self.colourram[idx + 1])
            }
            0x040C_000C => u32::from(self.dma_status) << 16,
            0x040E_0000..=0x040E_02FF => {
                let off = ((a - 0x040E_0000) >> 2) as usize;
                self.sound.read_u32(off)
            }
            0x0410_0000..=0x041F_FFFF => {
                let full_off =
                    (((self.cram_bank & 7) as usize) * 0x10_0000) + ((a - 0x0410_0000) as usize);
                u32::from_be_bytes([
                    self.char_ram[full_off],
                    self.char_ram[full_off + 1],
                    self.char_ram[full_off + 2],
                    self.char_ram[full_off + 3],
                ])
            }
            0x0420_0000..=0x043F_FFFF => self.gfx_flash_read_u32(((a - 0x0420_0000) >> 2) as usize),
            0x0500_0000 => self.port_inputs,
            0x0500_0004 => self.port_extra,
            0x0500_0A00..=0x0500_0A1F => 0xFFFF_FFFF,
            0x0500_1000..=0x0500_1203 => {
                let rel = a - 0x0500_1000;
                if (0x100..=0x17F).contains(&rel) {
                    let word = self.eeprom[((rel - 0x100) >> 2) as usize];
                    self.current_eeprom_read =
                        if (mask & 0xFF00_0000) != 0 { (word >> 16) as u16 } else { word as u16 };
                    0
                } else if rel == 0x200 {
                    if (mask & 0xFF00_0000) != 0 { 0 } else { u32::from(self.current_eeprom_read) }
                } else {
                    0
                }
            }
            0x0514_0000 => self.scsi.read(mask),
            0x0504_0000..=0x0504_FFFF => {
                let idx = ((a - 0x0504_0000) >> 1) as usize;
                let hi = self.ss_ram[idx & 0x7FFF];
                let lo = self.ss_ram[(idx + 1) & 0x7FFF];
                (u32::from(hi) << 16) | u32::from(lo)
            }
            0x0600_0000..=0x067F_FFFF => {
                self.flash_main_read_u32(0, ((a - 0x0600_0000) >> 2) as usize)
            }
            0x0680_0000..=0x06FF_FFFF => {
                self.flash_main_read_u32(1, ((a - 0x0680_0000) >> 2) as usize)
            }
            _ => 0,
        }
    }

    fn write_mmio_u32(&mut self, addr: u32, val: u32, mask: u32, at: u64) {
        let a = addr & !3;
        match a {
            0x0200_0000..=0x0207_FFFF => {
                let off = (a - 0x0200_0000) as usize;
                let cur = u32::from_be_bytes([
                    self.main_ram[off],
                    self.main_ram[off + 1],
                    self.main_ram[off + 2],
                    self.main_ram[off + 3],
                ]);
                let next = (cur & !mask) | (val & mask);
                self.main_ram[off..off + 4].copy_from_slice(&next.to_be_bytes());
            }
            0x0300_0000..=0x0300_03FF => {
                let off = (a - 0x0300_0000) as usize;
                let cur = u32::from_be_bytes([
                    self.fram[off],
                    self.fram[off + 1],
                    self.fram[off + 2],
                    self.fram[off + 3],
                ]);
                let next = (cur & !mask) | (val & mask);
                self.fram[off..off + 4].copy_from_slice(&next.to_be_bytes());
            }
            0x0400_0000..=0x0407_FFFF => {
                let idx = ((a - 0x0400_0000) >> 2) as usize;
                self.spriteram[idx] = (self.spriteram[idx] & !mask) | (val & mask);
            }
            0x0408_0000..=0x040B_FFFF => {
                let idx = ((a - 0x0408_0000) >> 1) as usize;
                if (mask & 0xFFFF_0000) != 0 {
                    let m = (mask >> 16) as u16;
                    let v = (val >> 16) as u16;
                    let next = (self.colourram[idx] & !m) | (v & m);
                    self.set_colour(idx, next, 0);
                }
                if (mask & 0x0000_FFFF) != 0 {
                    let m = mask as u16;
                    let v = val as u16;
                    let next = (self.colourram[idx + 1] & !m) | (v & m);
                    self.set_colour(idx + 1, next, 0);
                }
            }
            0x040C_0000..=0x040C_001F => {
                let idx = ((a - 0x040C_0000) >> 2) as usize;
                self.ppu_gscroll[idx] = (self.ppu_gscroll[idx] & !mask) | (val & mask);
            }
            0x040C_0020..=0x040C_005F => {
                let idx = ((a - 0x040C_0020) >> 2) as usize;
                self.ppu_tmap_regs[idx] = (self.ppu_tmap_regs[idx] & !mask) | (val & mask);
            }
            0x040C_0060..=0x040C_007F => {
                let idx = ((a - 0x040C_0060) >> 2) as usize;
                self.ppu_crtc_zoom[idx] = (self.ppu_crtc_zoom[idx] & !mask) | (val & mask);
            }
            0x040C_0080 => {
                if (mask & 0x0000_FFFF) != 0 {
                    self.write_sprite_dma(val as u16, mask as u16, at);
                }
            }
            0x040C_0084 => {
                if (mask & 0x0000_00FF) != 0 {
                    self.cram_bank = val;
                }
            }
            0x040C_0088 => {
                if (mask & 0xFF00_0000) != 0 {
                    self.cram_gfxflash_bank = ((val >> 16) & 0xFFFF).wrapping_sub(2);
                }
            }
            0x040C_0094..=0x040C_009B => {
                self.write_character_dma(((a - 0x040C_0094) >> 2) as usize, val, mask, at);
            }
            0x040C_00A0..=0x040C_00AF => {
                self.write_palette_dma(((a - 0x040C_00A0) >> 2) as usize, val, mask, at);
            }
            0x040E_0000..=0x040E_02FF => {
                let off = ((a - 0x040E_0000) >> 2) as usize;
                self.sound.write_u32(off, val, mask);
            }
            0x0410_0000..=0x041F_FFFF => {
                let full_off =
                    (((self.cram_bank & 7) as usize) * 0x10_0000) + ((a - 0x0410_0000) as usize);
                let cur = u32::from_be_bytes([
                    self.char_ram[full_off],
                    self.char_ram[full_off + 1],
                    self.char_ram[full_off + 2],
                    self.char_ram[full_off + 3],
                ]);
                let next = (cur & !mask) | (val & mask);
                self.char_ram[full_off..full_off + 4].copy_from_slice(&next.to_be_bytes());
            }
            0x0420_0000..=0x043F_FFFF => {
                self.gfx_flash_write_u32(((a - 0x0420_0000) >> 2) as usize, val, mask);
            }
            0x0500_1000..=0x0500_1203 => {
                let rel = a - 0x0500_1000;
                if (0x080..=0x0FF).contains(&rel) {
                    let idx = ((rel - 0x080) >> 2) as usize;
                    self.eeprom[idx] = (self.eeprom[idx] & !mask) | (val & mask);
                    self.sync_eeprom_bytes();
                }
            }
            0x0504_0000..=0x0504_FFFF => {
                let idx = ((a - 0x0504_0000) >> 1) as usize;
                if (mask & 0x00FF_0000) != 0 {
                    self.ss_ram[idx & 0x7FFF] = ((val >> 16) & 0xFF) as u8;
                }
                if (mask & 0x0000_00FF) != 0 {
                    self.ss_ram[(idx + 1) & 0x7FFF] = (val & 0xFF) as u8;
                }
            }
            0x0505_0000..=0x0505_002B => {
                let idx = ((a - 0x0505_0000) >> 1) as usize;
                if (mask & 0x00FF_0000) != 0 {
                    self.write_ss_reg(idx, ((val >> 16) & 0xFF) as u8);
                }
                if (mask & 0x0000_00FF) != 0 {
                    self.write_ss_reg(idx + 1, (val & 0xFF) as u8);
                }
            }
            0x0514_0000 => self.scsi.write(val, mask),
            0x0510_0000 => {
                self.irq12 = false;
                self.refresh_irq();
            }
            0x0511_0000 => {
                self.irq10 = false;
                self.refresh_irq();
            }
            0x0512_0000 => {
                self.irq14 = false;
                self.refresh_irq();
            }
            0x0513_0000 => {
                self.irq6 = false;
                self.refresh_irq();
            }
            0x0600_0000..=0x067F_FFFF => {
                self.flash_main_write_u32(0, ((a - 0x0600_0000) >> 2) as usize, val, mask);
            }
            0x0680_0000..=0x06FF_FFFF => {
                self.flash_main_write_u32(1, ((a - 0x0680_0000) >> 2) as usize, val, mask);
            }
            _ => {}
        }
    }

    #[inline]
    fn write_ss_reg(&mut self, reg: usize, data: u8) {
        match reg {
            0x07 => self.ss_hscroll = (self.ss_hscroll & 0xFF00) | u16::from(data),
            0x08 => self.ss_hscroll = (self.ss_hscroll & 0x00FF) | (u16::from(data) << 8),
            0x10 => self.ss_vscroll = (self.ss_vscroll & 0xFF00) | u16::from(data),
            0x11 => self.ss_vscroll = (self.ss_vscroll & 0x00FF) | (u16::from(data) << 8),
            0x12 => self.ss_pal_base = data,
            _ => {}
        }
    }

    // -------------------------------------------------------------------------
    // PPU Video Renderer (Sprites, 4 Tilemaps, Fullscreen Zoom, SS Overlay)
    // -------------------------------------------------------------------------

    #[allow(clippy::too_many_arguments)]
    fn draw_tile16_to_rb(
        &mut self,
        clip: ClipRect,
        code: u32,
        color: u32,
        granularity: u32,
        flipx: bool,
        flipy: bool,
        sx: i32,
        sy: i32,
        blend: bool,
        scalex: u32,
        scaley: u32,
    ) {
        if scalex == 0 || scaley == 0 || !clip.is_valid() {
            return;
        }
        let palbase = (granularity.wrapping_mul(color)) & 0x1_FFFF;
        let tile_off = ((code & 0x7FFF) as usize) * 256;

        // Fast unzoomed 1:1 horizontal span path (used by all tilemaps and 1:1 sprites).
        if scalex == 0x1_0000 && scaley == 0x1_0000 {
            let ex = sx + 16;
            let ey = sy + 16;
            if ex <= clip.left || sx > clip.right || ey <= clip.top || sy > clip.bottom {
                return;
            }
            let x0 = sx.max(clip.left);
            let x1 = ex.min(clip.right + 1);
            let y0 = sy.max(clip.top);
            let y1 = ey.min(clip.bottom + 1);
            let count = (x1 - x0) as usize;
            let src_x0 = (x0 - sx) as usize;

            for y in y0..y1 {
                let ty = if flipy { 15 - (y - sy) } else { y - sy } as usize;
                let src_row = &self.char_ram[tile_off + ty * 16..tile_off + ty * 16 + 16];
                let dst_start = (y as usize) * RB_WIDTH + (x0 as usize);
                let dst_row = &mut self.renderbuffer[dst_start..dst_start + count];

                if !blend {
                    if !flipx {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[src_x0 + dx]);
                            if c != 0 {
                                *dst = c | palbase;
                            }
                        }
                    } else {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[15 - (src_x0 + dx)]);
                            if c != 0 {
                                *dst = c | palbase;
                            }
                        }
                    }
                } else if granularity == 64 {
                    if !flipx {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[src_x0 + dx]);
                            if c != 0 {
                                *dst |= (c & 0x0F) << 13;
                            }
                        }
                    } else {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[15 - (src_x0 + dx)]);
                            if c != 0 {
                                *dst |= (c & 0x0F) << 13;
                            }
                        }
                    }
                } else {
                    let hi = (color & 1) << 16;
                    if !flipx {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[src_x0 + dx]);
                            if c != 0 {
                                *dst |= ((c & 1) << 15) | hi;
                            }
                        }
                    } else {
                        for (dx, dst) in dst_row.iter_mut().enumerate() {
                            let c = u32::from(src_row[15 - (src_x0 + dx)]);
                            if c != 0 {
                                *dst |= ((c & 1) << 15) | hi;
                            }
                        }
                    }
                }
            }
            return;
        }

        // General zoomed 16x16 tile blitter matching MAME `cps3_drawgfxzoom`.
        let sprite_w = ((u64::from(scalex) * 16 + 0x8000) >> 16) as i32;
        let sprite_h = ((u64::from(scaley) * 16 + 0x8000) >> 16) as i32;
        if sprite_w <= 0 || sprite_h <= 0 {
            return;
        }

        let mut sx_c = sx;
        let mut sy_c = sy;
        let mut ex = sx + sprite_w;
        let mut ey = sy + sprite_h;
        if ex <= clip.left || sx_c > clip.right || ey <= clip.top || sy_c > clip.bottom {
            return;
        }

        let mut dx = (16 << 16) / sprite_w;
        let mut dy = (16 << 16) / sprite_h;

        let mut x_index_base = if flipx {
            let b = (sprite_w - 1) * dx;
            dx = -dx;
            b
        } else {
            0
        };
        let mut y_index = if flipy {
            let b = (sprite_h - 1) * dy;
            dy = -dy;
            b
        } else {
            0
        };

        if sx_c < clip.left {
            let px = clip.left - sx_c;
            sx_c += px;
            x_index_base += px * dx;
        }
        if sy_c < clip.top {
            let px = clip.top - sy_c;
            sy_c += px;
            y_index += px * dy;
        }
        if ex > clip.right + 1 {
            ex = clip.right + 1;
        }
        if ey > clip.bottom + 1 {
            ey = clip.bottom + 1;
        }
        if ex <= sx_c || ey <= sy_c {
            return;
        }

        let hi_blend = (color & 1) << 16;
        for y in sy_c..ey {
            let ty = ((y_index >> 16) as usize) & 15;
            let src_row = &self.char_ram[tile_off + ty * 16..tile_off + ty * 16 + 16];
            let row_base = (y as usize) * RB_WIDTH;
            let mut x_index = x_index_base;

            if !blend {
                for x in sx_c..ex {
                    let c = u32::from(src_row[((x_index >> 16) as usize) & 15]);
                    if c != 0 {
                        self.renderbuffer[row_base + (x as usize)] = c | palbase;
                    }
                    x_index += dx;
                }
            } else if granularity == 64 {
                for x in sx_c..ex {
                    let c = u32::from(src_row[((x_index >> 16) as usize) & 15]);
                    if c != 0 {
                        self.renderbuffer[row_base + (x as usize)] |= (c & 0x0F) << 13;
                    }
                    x_index += dx;
                }
            } else {
                for x in sx_c..ex {
                    let c = u32::from(src_row[((x_index >> 16) as usize) & 15]);
                    if c != 0 {
                        self.renderbuffer[row_base + (x as usize)] |= ((c & 1) << 15) | hi_blend;
                    }
                    x_index += dx;
                }
            }
            y_index += dy;
        }
    }

    fn draw_tilemap_line(&mut self, tm_idx: usize, drawline: i32, clip: ClipRect) {
        let base = tm_idx * 4;
        let r0 = self.ppu_tmap_regs[base];
        let r1 = self.ppu_tmap_regs[base + 1];
        let r2 = self.ppu_tmap_regs[base + 2];
        if (r1 & 0x8000) == 0 {
            return;
        }

        let mut scrollx = ((r0 >> 16) & 0xFFFF) as i32;
        let mut scrolly = (r0 & 0xFFFF) as i32;
        let linescroll_enable = (r1 & 0x4000) != 0;
        let global_flip_x = (r1 & 0x0800) != 0;
        let global_flip_y = (r1 & 0x0400) != 0;
        let linebase = (((r2 >> 24) & 0x7F) as usize) << 10;
        let mapbase = (((r2 >> 16) & 0x7F) as usize) << 10;

        scrolly += 4;
        let mut line = (drawline + scrolly) & 0x3FF;
        if global_flip_y {
            line ^= 0x3FF;
        }
        let xflip_mask = if global_flip_x { 0x3F } else { 0 };
        let tileline = ((line >> 4) + 1) & 63;
        let tilesubline = (line & 15) as usize;

        if linescroll_enable {
            let ls_idx = (linebase + (((line + 16) & 0x3FF) as usize)) & (SPRITE_RAM_WORDS - 1);
            scrollx += ((self.spriteram[ls_idx] >> 16) & 0x3FF) as i32;
        }

        let start_tx = clip.left / 16;
        let end_tx = (clip.right / 16) + 2;
        let fine_x = scrollx.rem_euclid(16);
        let tile_scroll_x = scrollx.div_euclid(16);
        let row_base = (drawline as usize) * RB_WIDTH;

        for tx in start_tx..end_tx {
            let col = (((tx + tile_scroll_x) & 63) ^ xflip_mask) as usize;
            let map_idx = (mapbase + (tileline as usize) * 64 + col) & (SPRITE_RAM_WORDS - 1);
            let dat = self.spriteram[map_idx];

            let tileno = (dat >> 17) & 0x7FFF;
            let xflip = (((dat >> 12) & 1) != 0) ^ global_flip_x;
            let yflip = ((dat >> 11) & 1) != 0;
            let alpha = ((dat >> 10) & 1) != 0;
            let bpp64 = ((dat >> 9) & 1) != 0;
            let colour = dat & 0x01FF;
            let granularity = if bpp64 { 64u32 } else { 256u32 };
            let palbase = (granularity * colour) & 0x1_FFFF;

            let sx = tx * 16 - fine_x;
            let ex = sx + 16;
            if ex <= clip.left || sx > clip.right {
                continue;
            }
            let x0 = sx.max(clip.left);
            let x1 = ex.min(clip.right + 1);
            let ty = if yflip { 15 - tilesubline } else { tilesubline };
            let tile_row_off = (tileno as usize) * 256 + ty * 16;
            let src_row = &self.char_ram[tile_row_off..tile_row_off + 16];
            let src_x0 = (x0 - sx) as usize;
            let count = (x1 - x0) as usize;
            let dst_row =
                &mut self.renderbuffer[row_base + (x0 as usize)..row_base + (x0 as usize) + count];

            if !alpha {
                if !xflip {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[src_x0 + dx]);
                        if c != 0 {
                            *dst = c | palbase;
                        }
                    }
                } else {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[15 - (src_x0 + dx)]);
                        if c != 0 {
                            *dst = c | palbase;
                        }
                    }
                }
            } else if granularity == 64 {
                if !xflip {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[src_x0 + dx]);
                        if c != 0 {
                            *dst |= (c & 0x0F) << 13;
                        }
                    }
                } else {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[15 - (src_x0 + dx)]);
                        if c != 0 {
                            *dst |= (c & 0x0F) << 13;
                        }
                    }
                }
            } else {
                let hi = (colour & 1) << 16;
                if !xflip {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[src_x0 + dx]);
                        if c != 0 {
                            *dst |= ((c & 1) << 15) | hi;
                        }
                    }
                } else {
                    for (dx, dst) in dst_row.iter_mut().enumerate() {
                        let c = u32::from(src_row[15 - (src_x0 + dx)]);
                        if c != 0 {
                            *dst |= ((c & 1) << 15) | hi;
                        }
                    }
                }
            }
        }
    }

    fn draw_fg_layer(&self, fb: &mut [u8], width: usize, height: usize) {
        let pixels = fb.as_chunks_mut::<4>().0;
        let pal_rgba: &[[u8; 4]; CRAM_ENTRIES] =
            self.palette_rgba.as_slice().try_into().expect("colour RAM size");
        let scrolly = (-(i32::from(self.ss_vscroll as i16))) & 0x100;
        let pal_base_shift = usize::from(self.ss_pal_base) << 5;

        for line in 0..height {
            let y_scrolled = (line as i32) + scrolly;
            let map_row_off = (((y_scrolled >> 3) * 128) & 0x1FFF) as usize;
            let rowscroll =
                i32::from(self.ss_ram[(((y_scrolled - 1) & 0x1FF) as usize) * 2 + 0x2000]);
            let tile_y = line & 7;
            let dst_line = &mut pixels[line * width..(line + 1) * width];

            for x in 0..64i32 {
                let off = map_row_off + (x as usize) * 2;
                let data = u16::from_le_bytes([self.ss_ram[off], self.ss_ram[off + 1]]);
                let tile = usize::from(data & 0x01FF);
                let pal = (usize::from((data >> 9) & 0x1F) + pal_base_shift) * 16;
                let flipy = (data & 0x4000) != 0;
                let flipx = (data & 0x8000) != 0;
                let ty = if flipy { 7 - tile_y } else { tile_y };
                let gfx_off = 0x4000 + tile * 32 + ty * 4;
                // A row of pen 0 draws nothing.
                if self.ss_ram[gfx_off..gfx_off + 4] == [0; 4] {
                    continue;
                }

                // Draw at both base and wrapped +512 X coordinates.
                for base_sx in [x * 8 - rowscroll, 512 + x * 8 - rowscroll] {
                    if base_sx + 8 <= 0 || base_sx >= width as i32 {
                        continue;
                    }
                    let px0 = base_sx.max(0);
                    let px1 = (base_sx + 8).min(width as i32);
                    for px in px0..px1 {
                        let tx = if flipx { 7 - (px - base_sx) } else { px - base_sx } as usize;
                        let byte = self.ss_ram[gfx_off + (tx >> 1)];
                        let c = if (tx & 1) == 0 {
                            usize::from(byte & 0x0F)
                        } else {
                            usize::from(byte >> 4)
                        };
                        if c != 0 {
                            dst_line[px as usize] = pal_rgba[(pal + c) & 0x1_FFFF];
                        }
                    }
                }
            }
        }
    }

    fn render_frame(&mut self, fb: &mut Vec<u8>) {
        // Dynamic screen width check from CRTC registers (384 standard, 496 widescreen).
        let crtc_w =
            ((self.ppu_crtc_zoom[1] >> 16) as i32) - ((self.ppu_crtc_zoom[0] & 0xFFFF) as i32);
        if (64..=MAX_WIDTH as i32).contains(&crtc_w) && crtc_w as usize != self.screen_width {
            self.screen_width = crtc_w as usize;
        }
        let width = self.screen_width;
        let height = SCREEN_HEIGHT;
        let needed = width * height * 4;
        if fb.len() != needed {
            fb.resize(needed, 0);
        }

        let mut fz_x = self.ppu_crtc_zoom[3] & 0xFF;
        let mut fz_y = self.ppu_crtc_zoom[7] & 0xFF;
        if fz_x == 0 {
            fz_x = 0x40;
        } else if fz_x > 0x80 {
            fz_x = 0x80;
        }
        if fz_y == 0 {
            fz_y = 0x40;
        } else if fz_y > 0x80 {
            fz_y = 0x80;
        }
        let fszx = (fz_x << 16) / 0x40;
        let fszy = (fz_y << 16) / 0x40;

        let rb_clip = if fz_x == 0x40 && fz_y == 0x40 {
            ClipRect { left: 0, right: (width as i32) - 1, top: 0, bottom: (height as i32) - 1 }
        } else {
            let r = ((((width as u32) * fszx + 0x8000) >> 16) as i32 - 1)
                .clamp(0, (RB_WIDTH as i32) - 1);
            let b = ((((height as u32) * fszy + 0x8000) >> 16) as i32 - 1)
                .clamp(0, (RB_HEIGHT as i32) - 1);
            ClipRect { left: 0, right: r, top: 0, bottom: b }
        };

        // Clear active renderbuffer rectangle.
        let clear_w = (rb_clip.right - rb_clip.left + 1) as usize;
        for y in rb_clip.top..=rb_clip.bottom {
            let row = (y as usize) * RB_WIDTH + (rb_clip.left as usize);
            self.renderbuffer[row..row + clear_w].fill(0);
        }

        const TILES_TABLE: [i32; 4] = [8, 1, 2, 4];

        // Walk sprite display list (main records + sublists / tilemap commands).
        for i in (0..(0x2000 / 4)).step_by(4) {
            let m0 = self.spritelist[i];
            if (m0 & 0x8000_0000) != 0 {
                break;
            }
            let m1 = self.spritelist[i + 1];
            let m2 = self.spritelist[i + 2];

            let gscroll = ((m0 >> 28) & 7) as usize;
            let length = ((m0 >> 16) & 0x01FF) as usize;
            let start = (((m0 & 0x7FF0) >> 4) as usize) << 6;

            let xpos = ((m1 >> 16) & 0x03FF) as i32;
            let ypos = (m1 & 0x03FF) as i32;

            let whichbpp = (m2 & 0x4000_0000) != 0;
            let whichpal = (m2 & 0x2000_0000) != 0;
            let global_xflip = (m2 & 0x1000_0000) != 0;
            let global_yflip = (m2 & 0x0800_0000) != 0;
            let global_alpha = (m2 & 0x0400_0000) != 0;
            let global_bpp = (m2 & 0x0200_0000) != 0;
            let global_pal = (m2 >> 16) & 0x01FF;

            let gscrollx = ((self.ppu_gscroll_buff[gscroll] >> 16) & 0x03FF) as i32;
            let gscrolly = (self.ppu_gscroll_buff[gscroll] & 0x03FF) as i32;

            for j in (0..length * 4).step_by(4) {
                let idx = start + j;
                if idx + 2 >= SPRITE_RAM_WORDS {
                    break;
                }
                let value1 = self.spritelist[idx];
                let value2 = self.spritelist[idx + 1];
                let value3 = self.spritelist[idx + 2];

                let ysize_raw = ((value3 >> 2) & 3) as usize;
                if ysize_raw == 0 {
                    continue;
                }
                let xsize_raw = (value3 & 3) as usize;

                let mut xpos2 = ((value2 >> 16) & 0x03FF) as i32;
                let mut ypos2 = (value2 & 0x03FF) as i32;
                let ysizedraw2 = ((value3 >> 24) & 0x7F) + 1;
                let xsizedraw2 = ((value3 >> 16) & 0x7F) + 1;

                if xsize_raw == 0 {
                    // Tilemap scanline strip command.
                    let tm_num = ((value3 >> 4) & 3) as usize;
                    for yy in 0..ysizedraw2 as i32 {
                        let cury = (!(ypos2 + gscrolly - yy) - 18) & 0x3FF;
                        if cury >= rb_clip.top && cury <= rb_clip.bottom {
                            self.draw_tilemap_line(tm_num, cury, rb_clip);
                        }
                    }
                } else {
                    let tileno = (value1 >> 17) & 0x7FFF;
                    let flipx = (((value1 >> 12) & 1) != 0) ^ global_xflip;
                    let flipy = (((value1 >> 11) & 1) != 0) ^ global_yflip;
                    let alpha = (value1 & 0x0400) != 0;
                    let bpp = (value1 & 0x0200) != 0;
                    let pal = value1 & 0x01FF;

                    let ysize_tiles = TILES_TABLE[ysize_raw];
                    let xsize_tiles = TILES_TABLE[xsize_raw];

                    let xinc = (xsizedraw2 << 16) / (xsize_tiles as u32);
                    let yinc = (ysizedraw2 << 16) / (ysize_tiles as u32);
                    let mut xscale = xinc / 16;
                    let mut yscale = yinc / 16;
                    if (xscale & 0xFFFF) != 0 {
                        xscale += 0x1000;
                    }
                    if (yscale & 0xFFFF) != 0 {
                        yscale += 0x1000;
                    }

                    let xsize_m1 = xsize_tiles - 1;
                    let ysize_m1 = ysize_tiles - 1;

                    if !flipx {
                        xpos2 += (xsizedraw2 / 2) as i32;
                        xpos2 -= (((xsize_m1 + 1) as u32 * xinc) >> 16) as i32;
                    } else {
                        xpos2 -= (xsizedraw2 / 2) as i32;
                        xpos2 += ((xsize_m1 as u32 * xinc) >> 16) as i32;
                    }
                    ypos2 += (ysizedraw2 / 2) as i32;
                    if flipy {
                        ypos2 -= ((ysize_m1 as u32 * yinc) >> 16) as i32;
                    }

                    let actualpal = if whichpal { global_pal } else { pal };
                    let is_64 = if whichbpp { global_bpp } else { bpp };
                    let granularity = if is_64 { 64u32 } else { 256u32 };
                    let blend = global_alpha || alpha;

                    let mut count = 0u32;
                    for xx in 0..xsize_tiles {
                        let mut cur_x = if !flipx {
                            xpos + xpos2 + (((xx as u32 * xinc) >> 16) as i32)
                        } else {
                            xpos + xpos2 - (((xx as u32 * xinc) >> 16) as i32)
                        };
                        cur_x = (cur_x + gscrollx + 1) & 0x3FF;
                        if (cur_x & 0x200) != 0 {
                            cur_x -= 0x400;
                        }

                        for yy in 0..ysize_tiles {
                            let mut cur_y = if flipy {
                                ypos + ypos2 + (((yy as u32 * yinc) >> 16) as i32)
                            } else {
                                ypos + ypos2 - (((yy as u32 * yinc) >> 16) as i32)
                            };
                            cur_y = (0x3FF - (cur_y + gscrolly) - 17) & 0x3FF;
                            if (cur_y & 0x200) != 0 {
                                cur_y -= 0x400;
                            }

                            self.draw_tile16_to_rb(
                                rb_clip,
                                tileno.wrapping_add(count),
                                actualpal,
                                granularity,
                                flipx,
                                flipy,
                                cur_x,
                                cur_y,
                                blend,
                                xscale,
                                yscale,
                            );
                            count += 1;
                        }
                    }
                }
            }
        }

        // Convert renderbuffer palette indices to RGBA8888 (with optional fullscreen zoom).
        let pixels = fb.as_chunks_mut::<4>().0;
        // A fixed-size view: indices masked to 17 bits need no bounds check.
        let pal: &[[u8; 4]; CRAM_ENTRIES] =
            self.palette_rgba.as_slice().try_into().expect("colour RAM size");
        if fz_x == 0x40 && fz_y == 0x40 {
            for y in 0..height {
                let src = &self.renderbuffer[y * RB_WIDTH..y * RB_WIDTH + width];
                let dst = &mut pixels[y * width..(y + 1) * width];
                for (d, &s) in dst.iter_mut().zip(src.iter()) {
                    *d = pal[(s & 0x1_FFFF) as usize];
                }
            }
        } else {
            let mut srcy = 0u32;
            for y in 0..height {
                let sy = ((srcy >> 16) as usize).min(RB_HEIGHT - 1);
                let src = &self.renderbuffer[sy * RB_WIDTH..];
                let dst = &mut pixels[y * width..(y + 1) * width];
                let mut srcx = 0u32;
                for d in dst.iter_mut() {
                    let sx = ((srcx >> 16) as usize).min(RB_WIDTH - 1);
                    *d = pal[(src[sx] & 0x1_FFFF) as usize];
                    srcx = srcx.wrapping_add(fszx);
                }
                srcy = srcy.wrapping_add(fszy);
            }
        }

        // Draw SS 8x8x4bpp foreground overlay directly onto the RGBA framebuffer.
        self.draw_fg_layer(fb, width, height);
    }
}

impl Sh2Bus for Cps3Hardware {
    /// Main RAM; the boot flash; the program SIMMs while they read as an array, which only a CPU
    /// write (a flash command) changes; and the first PPU scroll registers, which read as 0
    /// (`read_mmio_u32`; Red Earth's idle loop reads one).
    #[inline]
    fn plain(&self, addr: u32) -> Plain {
        let a = addr & 0x1FFF_FFFF;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            Plain::ReadWrite
        } else if a < BIOS_SIZE as u32
            || ((0x0600_0000..0x0700_0000).contains(&a) && self.prog_read[((a >> 23) & 1) as usize])
            || (0x040C_0000..0x040C_000C).contains(&a)
        {
            Plain::Read
        } else {
            Plain::No
        }
    }

    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x1FFF_FFFE;
        // Games run from the program SIMMs; ours from the boot flash.
        if (0x0600_0000..0x0700_0000).contains(&a) {
            let off = (a - 0x0600_0000) as usize;
            return u16::from_be_bytes([
                self.decrypted_gamerom[off],
                self.decrypted_gamerom[off + 1],
            ]);
        }
        if a < BIOS_SIZE as u32 {
            let off = a as usize;
            return u16::from_be_bytes([self.bios_decrypted[off], self.bios_decrypted[off + 1]]);
        }
        if (0x0200_0000..0x0208_0000).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        self.read_u16(addr, at)
    }

    #[inline]
    fn fetch_internal_ram(
        &mut self,
        addr: u32,
        internal_ram: &[u8; 4096],
        _at: u64,
    ) -> Option<u16> {
        let off = (addr & 0x0FFE) as usize;
        let raw = u16::from_be_bytes([internal_ram[off], internal_ram[off + 1]]);
        let mask = cps3_mask(addr & !3, self.meta.key1, self.meta.key2, self.meta.alt_encryption);
        let shift = if (addr & 2) == 0 { 16 } else { 0 };
        Some(raw ^ ((mask >> shift) as u16))
    }

    #[inline]
    fn dma_read_u8(&mut self, addr: u32, at: u64) -> u8 {
        let a = addr & 0x1FFF_FFFF;
        if a < BIOS_SIZE as u32 {
            return self.bios_raw[a as usize];
        }
        if (0x0600_0000..0x0700_0000).contains(&a) {
            let slot = usize::from(a >= 0x0680_0000);
            let word_off = ((a & 0x7F_FFFF) >> 2) as usize;
            let raw = self.flash_main_read_raw_u32(slot, word_off);
            let shift = (3 - (a & 3)) * 8;
            return ((raw >> shift) & 0xFF) as u8;
        }
        self.read_u8(addr, at)
    }

    #[inline]
    fn dma_read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x1FFF_FFFE;
        if a < BIOS_SIZE as u32 {
            let off = a as usize;
            return u16::from_be_bytes([self.bios_raw[off], self.bios_raw[off + 1]]);
        }
        if (0x0600_0000..0x0700_0000).contains(&a) {
            let slot = usize::from(a >= 0x0680_0000);
            let word_off = ((a & 0x7F_FFFF) >> 2) as usize;
            let raw = self.flash_main_read_raw_u32(slot, word_off);
            return if (a & 2) == 0 { (raw >> 16) as u16 } else { raw as u16 };
        }
        self.read_u16(addr, at)
    }

    #[inline]
    fn dma_read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr & 0x1FFF_FFFC;
        if a < BIOS_SIZE as u32 {
            let off = a as usize;
            return u32::from_be_bytes([
                self.bios_raw[off],
                self.bios_raw[off + 1],
                self.bios_raw[off + 2],
                self.bios_raw[off + 3],
            ]);
        }
        if (0x0600_0000..0x0700_0000).contains(&a) {
            let slot = usize::from(a >= 0x0680_0000);
            let word_off = ((a & 0x7F_FFFF) >> 2) as usize;
            return self.flash_main_read_raw_u32(slot, word_off);
        }
        self.read_u32(addr, at)
    }

    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x1FFF_FFFF;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            return self.main_ram[(a - 0x0200_0000) as usize];
        }
        if (0x0600_0000..0x0700_0000).contains(&a) && self.prog_read[((a >> 23) & 1) as usize] {
            return self.prog_image()[(a - 0x0600_0000) as usize];
        }
        self.read_u8_slow(a)
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x1FFF_FFFE;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            return u16::from_be_bytes([self.main_ram[off], self.main_ram[off + 1]]);
        }
        if (0x0600_0000..0x0700_0000).contains(&a) && self.prog_read[((a >> 23) & 1) as usize] {
            let off = (a - 0x0600_0000) as usize;
            let src = self.prog_image();
            return u16::from_be_bytes([src[off], src[off + 1]]);
        }
        self.read_u16_slow(a)
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, _at: u64) -> u32 {
        let a = addr & 0x1FFF_FFFC;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            return u32::from_be_bytes([
                self.main_ram[off],
                self.main_ram[off + 1],
                self.main_ram[off + 2],
                self.main_ram[off + 3],
            ]);
        }
        if (0x0600_0000..0x0700_0000).contains(&a) && self.prog_read[((a >> 23) & 1) as usize] {
            let off = (a - 0x0600_0000) as usize;
            let src = self.prog_image();
            return u32::from_be_bytes([src[off], src[off + 1], src[off + 2], src[off + 3]]);
        }
        self.read_u32_slow(a)
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, at: u64) {
        let a = addr & 0x1FFF_FFFF;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            self.main_ram[(a - 0x0200_0000) as usize] = val;
            return;
        }
        let shift = (3 - (a & 3)) * 8;
        self.write_mmio_u32(a, u32::from(val) << shift, 0xFFu32 << shift, at);
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x1FFF_FFFE;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            self.main_ram[off..off + 2].copy_from_slice(&val.to_be_bytes());
            return;
        }
        let shift = if (a & 2) == 0 { 16 } else { 0 };
        self.write_mmio_u32(a, u32::from(val) << shift, 0xFFFFu32 << shift, at);
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr & 0x1FFF_FFFC;
        if (0x0200_0000..0x0208_0000).contains(&a) {
            let off = (a - 0x0200_0000) as usize;
            self.main_ram[off..off + 4].copy_from_slice(&val.to_be_bytes());
            return;
        }
        if (0x0400_0000..0x0408_0000).contains(&a) {
            self.spriteram[((a - 0x0400_0000) >> 2) as usize] = val;
            return;
        }
        self.write_mmio_u32(a, val, 0xFFFF_FFFF, at);
    }

    #[inline(always)]
    fn irq_level(&self) -> u8 {
        self.irq_lvl
    }
}

/// Capcom CPS-3 (`cps3`) arcade driver implementing [`ArcadeDriver`].
pub struct Cps3Driver {
    rom_set: &'static cab_rom::RomSetDesc,
    cpu: Sh2,
    hw: Cps3Hardware,
    fb: Vec<u8>,
    sound_buf: Vec<i16>,
    mixer: AudioMixer,
    snd_frac: u64,
    out_frac: u64,
    frame_count: u64,
}

impl Cps3Driver {
    /// The SIMMs as they are now: `(program SIMMs, graphics and sound SIMMs)`.
    pub(crate) fn simms(&self) -> (&[u8], &[u8]) {
        (&self.hw.user4_raw, &self.hw.user5)
    }

    /// Changes bytes of the boot flash (CPU view), for `cabemu-dev cps3 watch --poke`.
    pub(crate) fn poke_boot_flash(&mut self, pokes: &[(u32, u8)]) {
        for &(a, v) in pokes {
            if let Some(b) = self.hw.bios_decrypted.get_mut(a as usize) {
                *b = v;
            }
        }
        let meta = self.hw.meta;
        Cps3Hardware::decrypt_region_into(&self.hw.bios_decrypted, &mut self.hw.bios_raw, 0, meta);
    }

    /// One frame, with `run` stepping the CPU to each stop: `Sh2::run` for play, or a
    /// watching loop for `cabemu-dev cps3 watch`.
    fn run_frame<R: FnMut(&mut Sh2, &mut Cps3Hardware, u64)>(
        &mut self,
        input: &FrameInput,
        render_video: bool,
        render_audio: bool,
        mut run: R,
    ) {
        self.hw.latch_inputs(input);
        let (start_i64, frame_end) =
            frame::bounds_rate(self.cpu.cycles(), CPU_CLOCK_HZ, REFRESH_NUM, REFRESH_DEN);
        let start_cyc = start_i64.max(0) as u64;
        let span_cyc = frame_end.saturating_sub(start_cyc);
        let vbl_cyc = start_cyc + (span_cyc * 224) / 264;
        let mut vbl_fired = false;

        let sound_samples = frame_audio_samples(
            SOUND_RATE_NUM,
            SOUND_RATE_DEN,
            REFRESH_NUM,
            REFRESH_DEN,
            &mut self.snd_frac,
        );
        self.sound_buf.clear();

        const SLICES: usize = 16;
        let mut produced = 0usize;

        for s in 1..=SLICES {
            let slice_end = if s == SLICES {
                frame_end
            } else {
                start_cyc + (span_cyc * s as u64) / SLICES as u64
            };

            while self.cpu.cycles() < slice_end {
                let mut next_stop = slice_end.min(self.hw.next_timer_cycle());
                if !vbl_fired && vbl_cyc < next_stop {
                    next_stop = vbl_cyc;
                }
                run(&mut self.cpu, &mut self.hw, next_stop);
                let now = self.cpu.cycles();
                self.hw.check_timers(now);
                if !vbl_fired && now >= vbl_cyc {
                    self.hw.irq12 = true;
                    self.hw.refresh_irq();
                    vbl_fired = true;
                }
            }

            let target_samples = (sound_samples * s) / SLICES;
            let count = target_samples.saturating_sub(produced);
            produced = target_samples;
            if render_audio {
                self.hw.sound.generate_samples(&self.hw.user5, count, &mut self.sound_buf);
            } else if count > 0 {
                // Keep voice positions deterministic even when audio rendering is skipped.
                let mut scratch = Vec::new();
                self.hw.sound.generate_samples(&self.hw.user5, count, &mut scratch);
            }
        }

        let out_frames = frame_audio_samples(
            u64::from(DEFAULT_SAMPLE_RATE),
            1,
            REFRESH_NUM,
            REFRESH_DEN,
            &mut self.out_frac,
        );
        self.mixer.begin_frame(out_frames);
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.sound_buf, 256);
        }
        self.mixer.finish_frame(false);

        if render_video {
            self.hw.render_frame(&mut self.fb);
        }
        self.frame_count = self.frame_count.wrapping_add(1);
    }

    /// Creates and resets a new Capcom CPS-3 driver instance.
    ///
    /// # Errors
    /// Returns an error if the driver cannot start (it needs no file beyond the game's SIMMs).
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        Self::new_with(rom_set, config, true)
    }

    /// As [`Self::new`]; `simm_dumps == false` starts with blank SIMMs whatever the zip
    /// holds (for `cabemu-dev cps3`).
    pub(crate) fn new_with(
        rom_set: &LoadedRomSet,
        config: &DriverConfig,
        simm_dumps: bool,
    ) -> Result<Self, String> {
        let mut hw = Cps3Hardware::new_with(rom_set, config, simm_dumps)?;
        let mut cpu = Sh2::new();
        cpu.reset(&mut hw);
        Ok(Self {
            rom_set: rom_set.desc,
            cpu,
            hw,
            fb: vec![0u8; DEFAULT_WIDTH * SCREEN_HEIGHT * 4],
            sound_buf: Vec::with_capacity(2048),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            snd_frac: 0,
            out_frac: 0,
            frame_count: 0,
        })
    }
}

impl ArcadeDriver for Cps3Driver {
    fn rom_set(&self) -> &'static cab_rom::RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        let media = if self.hw.meta.is_cd_set { "CD" } else { "NO-CD SIMM" };
        format!(
            "Capcom CPS-3 ({media}): SH7604 @ 25 MHz, CPS-3 PPU + SS ({}x{SCREEN_HEIGHT}), 16-ch CPS-3 PCM",
            self.hw.screen_width
        )
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.cpu.set_idle_skip(self.hw.config.cpu != CpuMode::Plain);
        self.run_frame(input, render_video, render_audio, |cpu, hw, until| cpu.run(hw, until));
    }

    fn reset(&mut self) {
        self.hw.reset_volatile();
        self.hw.rebuild_decrypted_caches();
        self.cpu = Sh2::new();
        self.cpu.reset(&mut self.hw);
        self.mixer.reset();
        self.snd_frac = 0;
        self.out_frac = 0;
        self.frame_count = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.hw.screen_width as u32,
            height: SCREEN_HEIGHT as u32,
            rgba: &self.fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"CPS3", 4, |io, ver| {
            self.cpu.state(io);
            io.bytes(&mut self.hw.main_ram);
            io.bytes(&mut self.hw.fram);
            for w in &mut self.hw.spriteram {
                w.state(io);
            }
            for w in &mut self.hw.spritelist {
                w.state(io);
            }
            for c in &mut self.hw.colourram {
                c.state(io);
            }
            io.bytes(&mut self.hw.char_ram);
            io.bytes(&mut self.hw.ss_ram);
            for e in &mut self.hw.eeprom {
                e.state(io);
            }
            for g in &mut self.hw.ppu_gscroll {
                g.state(io);
            }
            for g in &mut self.hw.ppu_gscroll_buff {
                g.state(io);
            }
            for t in &mut self.hw.ppu_tmap_regs {
                t.state(io);
            }
            for c in &mut self.hw.ppu_crtc_zoom {
                c.state(io);
            }
            self.hw.ss_hscroll.state(io);
            self.hw.ss_vscroll.state(io);
            self.hw.ss_pal_base.state(io);
            let mut sw = self.hw.screen_width as u32;
            sw.state(io);
            if io.loading() {
                self.hw.screen_width = (sw as usize).clamp(64, MAX_WIDTH);
            }

            self.hw.cram_bank.state(io);
            self.hw.cram_gfxflash_bank.state(io);
            self.hw.current_eeprom_read.state(io);
            self.hw.paldma_source.state(io);
            self.hw.paldma_realsource.state(io);
            self.hw.paldma_dest.state(io);
            self.hw.paldma_fade.state(io);
            self.hw.paldma_other2.state(io);
            self.hw.paldma_length.state(io);
            self.hw.chardma_source.state(io);
            self.hw.chardma_other.state(io);
            self.hw.current_table_address.state(io);
            self.hw.dma_status.state(io);
            self.hw.spritelist_dma.state(io);
            self.hw.last_normal_byte.state(io);
            self.hw.lastb.state(io);
            self.hw.lastb2.state(io);

            self.hw.irq14.state(io);
            self.hw.irq12.state(io);
            self.hw.irq10.state(io);
            self.hw.irq6.state(io);
            if io.loading() {
                self.hw.refresh_irq();
            }
            self.hw.dma_irq_cycle.state(io);
            self.hw.spr_dma_cycle.state(io);

            for slot in &mut self.hw.simm_main {
                for chip in slot {
                    chip.state(io);
                }
            }
            for slot in &mut self.hw.simm_gfx {
                for chip in slot {
                    chip.state(io);
                }
            }

            self.hw.sound.state(io);
            self.snd_frac.state(io);
            self.out_frac.state(io);
            self.frame_count.state(io);
            self.mixer.state(io);
            // v2: the SIMM flash blocks programmed or erased since load.
            if ver >= 2 {
                self.hw.flash_state(io);
            }
            // v3: the WD33C93A.
            if ver >= 3 {
                self.hw.scsi.state_controller(io);
            }
            // v4: the CD-ROM drive.
            if ver >= 4 {
                self.hw.scsi.state_drive(io);
            }

            if io.loading() {
                self.hw.rebuild_palette();
                self.hw.rebuild_decrypted_caches();
                self.hw.refresh_prog_read();
                self.hw.sync_eeprom_bytes();
                let needed = self.hw.screen_width * SCREEN_HEIGHT * 4;
                if self.fb.len() != needed {
                    self.fb.resize(needed, 0);
                }
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        Some(&self.hw.eeprom_bytes)
    }

    fn load_nvram(&mut self, data: &[u8]) {
        let n = data.len().min(128);
        self.hw.eeprom_bytes[..n].copy_from_slice(&data[..n]);
        for (i, w) in self.hw.eeprom.iter_mut().enumerate() {
            let off = i * 4;
            *w = u32::from_be_bytes([
                self.hw.eeprom_bytes[off],
                self.hw.eeprom_bytes[off + 1],
                self.hw.eeprom_bytes[off + 2],
                self.hw.eeprom_bytes[off + 3],
            ]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Factory function registered in `sh2_arcade::drivers()`.
///
/// # Errors
/// Returns an error if required ROM regions are missing.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(Cps3Driver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn feistel_mask_matches_known_properties() {
        // Unencrypted mode (alt_encryption == 2) always yields 0.
        assert_eq!(cps3_mask(0x0600_0000, 0xFFFF_FFFF, 0xFFFF_FFFF, 2), 0);

        // Standard mode returns symmetric 16-bit halfwords (val | (val << 16)).
        let m = cps3_mask(0x0600_0000, 0xa554_32b4, 0x0c12_9981, 0);
        assert_eq!(m & 0xFFFF, m >> 16);

        // Deterministic & non-trivial for SFIII 3rd Strike key pair.
        let m0 = cps3_mask(0x0000_0000, 0xa554_32b4, 0x0c12_9981, 0);
        let m4 = cps3_mask(0x0000_0004, 0xa554_32b4, 0x0c12_9981, 0);
        assert_ne!(m0, m4);
    }

    #[test]
    fn sound_asic_generates_non_zero_pcm() {
        let mut snd = Cps3Sound::new();
        let mut rom = vec![0u8; 0x200];
        for (i, b) in rom.iter_mut().enumerate() {
            *b = ((i as i8).wrapping_mul(3)) as u8;
        }
        // Start = 0x40_0000 (swapped u16 halves: hi=0x0000, lo=0x0040 -> 0x0000_0040)
        snd.write_u32(1, 0x0000_0040, 0xFFFF_FFFF);
        // Loop enable = 1
        snd.write_u32(2, 0x0000_0001, 0xFFFF_FFFF);
        // Step = 0x1000 (1.0x), loop low = 0x0000
        snd.write_u32(3, 0x1000_0000, 0xFFFF_FFFF);
        // Loop high = 0x0040
        snd.write_u32(4, 0x0000_0040, 0xFFFF_FFFF);
        // End = 0x40_0100 (swapped u16 halves: 0x0100_0040)
        snd.write_u32(5, 0x0100_0040, 0xFFFF_FFFF);
        // Volume R = 0x4000, Volume L = 0x4000
        snd.write_u32(7, 0x4000_4000, 0xFFFF_FFFF);
        // Key on voice 0
        snd.write_u32(0x80, 0x0001_0000, 0xFFFF_FFFF);

        let mut out = Vec::new();
        snd.generate_samples(&rom, 64, &mut out);
        assert_eq!(out.len(), 128);
        assert!(out.iter().any(|&s| s != 0));
    }

    #[test]
    fn fujitsu_flash_autoselect_and_program() {
        let mut chip = Fujitsu29f016a::new(true);
        assert_eq!(chip.read(0, 0x5A), 0x5A);

        assert_eq!(chip.write(0x555, 0xAA), FlashWriteEffect::None);
        assert_eq!(chip.write(0x2AA, 0x55), FlashWriteEffect::None);
        assert_eq!(chip.write(0x555, 0x90), FlashWriteEffect::None);
        assert_eq!(chip.read(0, 0x5A), Fujitsu29f016a::MFG_ID);
        assert_eq!(chip.read(1, 0x5A), Fujitsu29f016a::DEV_ID);
        assert_eq!(chip.read(2, 0x5A), 0x00);

        assert_eq!(chip.write(0, 0xF0), FlashWriteEffect::None);
        assert!(chip.is_read_array());

        assert_eq!(chip.write(0x555, 0xAA), FlashWriteEffect::None);
        assert_eq!(chip.write(0x2AA, 0x55), FlashWriteEffect::None);
        assert_eq!(chip.write(0x555, 0xA0), FlashWriteEffect::None);
        assert_eq!(chip.write(0x1234, 0x42), FlashWriteEffect::ProgramByte(0x1234, 0x42));
        assert!(chip.is_read_array());
    }
}

#[cfg(test)]
mod state_tests {
    use super::*;
    use cab_rom::{EmptyRomSource, Orientation, RomEntry, RomRegionDesc, ScreenSpec};

    macro_rules! simm {
        ($region:expr, $file:expr) => {
            RomRegionDesc {
                name: $region,
                total_size: 0x20_0000,
                fill_byte: 0xFF,
                entries: &[RomEntry {
                    name: $file,
                    size: 0x20_0000,
                    crc32: 0,
                    offset: 0,
                    flags: cab_rom::RomFlags::NONE,
                }],
            }
        };
    }

    static SET: cab_rom::RomSetDesc = cab_rom::RomSetDesc {
        shortname: "cps3boot",
        parent: None,
        bios: None,
        description: "Synthetic CPS-3 flash test",
        year: "1999",
        manufacturer: "test",
        driver_id: "cps3",
        screen: ScreenSpec {
            width: 384,
            height: 224,
            refresh_hz: 59.599,
            orientation: Orientation::Horizontal,
        },
        players: 2,
        buttons: 6,
        uses_pointer: false,
        uses_analog: false,
        regions: &[
            simm!("simm1.0", "c0"),
            simm!("simm1.1", "c1"),
            simm!("simm1.2", "c2"),
            simm!("simm1.3", "c3"),
        ],
    };

    fn driver() -> Cps3Driver {
        let chip = vec![0xFFu8; 0x20_0000];
        let zip = cab_rom::build_stored_zip(&[
            ("c0", &chip),
            ("c1", &chip),
            ("c2", &chip),
            ("c3", &chip),
        ]);
        let set = cab_rom::load_rom_set(&SET, &zip, &EmptyRomSource).expect("set loads");
        Cps3Driver::new(&set, &DriverConfig::default()).expect("driver starts")
    }

    /// Writes the same command byte to all four chips of SIMM 1 at chip address `a`.
    fn cmd(drv: &mut Cps3Driver, a: u32, byte: u8) {
        drv.hw.write_u32(0x0600_0000 + a * 4, u32::from_be_bytes([byte; 4]), 0);
    }

    fn program(drv: &mut Cps3Driver, a: u32, word: u32) {
        cmd(drv, 0x555, 0xAA);
        cmd(drv, 0x2AA, 0x55);
        cmd(drv, 0x555, 0xA0);
        drv.hw.write_u32(0x0600_0000 + a * 4, word, 0);
    }

    fn erase_chips(drv: &mut Cps3Driver) {
        for b in [0xAA, 0x55, 0x80, 0xAA, 0x55] {
            cmd(drv, if b == 0x55 { 0x2AA } else { 0x555 }, b);
        }
        cmd(drv, 0x555, 0x10);
    }

    fn save(drv: &mut Cps3Driver) -> Vec<u8> {
        let mut io = StateIo::save();
        drv.state(&mut io);
        io.into_bytes()
    }

    fn load(drv: &mut Cps3Driver, bytes: Vec<u8>) {
        let mut io = StateIo::load(bytes);
        drv.state(&mut io);
        assert!(io.failed().is_none(), "{:?}", io.failed());
    }

    #[test]
    fn simm_flash_travels_in_savestates() {
        let mut drv = driver();
        program(&mut drv, 0x1000, 0x1234_5678);
        assert_eq!(drv.hw.flash_main_read_raw_u32(0, 0x1000), 0x1234_5678);
        let snap = save(&mut drv);

        // Changes after the save are undone by loading it, in this driver and in a new one.
        erase_chips(&mut drv);
        program(&mut drv, 0x40_000, 0x0000_0000);
        assert_eq!(drv.hw.flash_main_read_raw_u32(0, 0x1000), 0xFFFF_FFFF);
        load(&mut drv, snap.clone());
        assert_eq!(drv.hw.flash_main_read_raw_u32(0, 0x1000), 0x1234_5678);
        assert_eq!(drv.hw.flash_main_read_raw_u32(0, 0x40_000), 0xFFFF_FFFF);
        assert_eq!(drv.hw.decrypted_gamerom[0x4000..0x4004], 0x1234_5678u32.to_be_bytes());

        let mut fresh = driver();
        load(&mut fresh, snap);
        assert_eq!(fresh.hw.flash_main_read_raw_u32(0, 0x1000), 0x1234_5678);

        // A state saved before any change puts the flash back as it was loaded.
        let mut clean = driver();
        let clean_snap = save(&mut clean);
        load(&mut drv, clean_snap);
        assert_eq!(drv.hw.flash_main_read_raw_u32(0, 0x1000), 0xFFFF_FFFF);
    }

    #[test]
    fn savestate_layout_is_pinned() {
        let mut drv = driver();
        let mut io = StateIo::probe();
        drv.state(&mut io);
        assert_eq!(io.shape_hash(), 0x40E6_995C_ED26_3A03, "CPS3 section layout changed");
    }
}
