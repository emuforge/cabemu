//! Banpresto / Konami Dragon Ball Z (`dbz`, `dbza`, `dbz2`, 1993-1994) arcade board driver.
//!
//! Hardware:
//! - Main CPU: Motorola MC68000 @ 16.000 MHz
//! - Sound CPU: Zilog Z80 @ 4.000 MHz
//! - Sound: Yamaha YM2151 OPM @ 4.000 MHz (IRQ -> Z80 `/INT`) + OKI MSM6295 @ 1.056 MHz
//!   (Pin 7 HIGH -> `/132` = 8,000 Hz) + 8-bit sound latch + Z80 NMI trigger
//! - Video: Konami `056832` (4bpp, `rom_word_8000_r`) + `053246`/`053247` 4bpp sprites
//!   (`dx = -87, dy = 32`) + `053251` priority encoder + `053252` CCU (INT1 ack -> clear IPL 2)
//!   + dual `053936` PSAC2 64x32 16x16 4bpp ROZ tilemaps (`(-46, -16)`, wrap enabled)
//!   + 8192-entry big-endian `xRGB_555` palette RAM (`0x4A8000..=0x4ABFFF`)
//! - Screen: `384x256` visible (`512x320` total) @ `55.0 Hz`
//!
//! Hardware facts derived from audited MAME `mame0289` (`dbz.cpp`, `BSD-3-Clause`).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68000::{Bus as M68kBus, Cpu as M68kCpu};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{interleave_64_word, konami_sortlayers5};
use crate::konami::chips::{
    GfxBank, K053247, K053251, K053252, K053936, K055673Layout, K056832, K056832Bpp,
    KonamiPalFormat, KonamiPalette, KonamiSurface, decode_xrgb555, k053246::K053247Sprite,
    k056832::K056832Tile, state_u16_slice,
};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// Registered driver family identifier for Dragon Ball Z (`dbz`, `dbza`, `dbz2`).
pub const DRIVER_ID: &str = "konami_dbz";

const SCREEN_W: u32 = 384;
const SCREEN_H: u32 = 256;
const REFRESH_HZ: f64 = 55.0;
const TOTAL_SCANLINES: usize = 320;
const VBLANK_OUT_SCANLINE: usize = 256;

const M68K_CLOCK_HZ: f64 = 16_000_000.0;
const Z80_CLOCK_HZ: f64 = 4_000_000.0;

/// Exact Z80 T-states per YM2151 sample (`4,000,000 / (4,000,000 / 64) = 64`).
const Z80_CYCLES_PER_YM_SAMPLE: u64 = 64;
/// Exact Z80 T-states per OKI6295 sample (`4,000,000 / (1,056,000 / 132) = 500`).
const Z80_CYCLES_PER_OKI_SAMPLE: u64 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DbzVariant {
    Dbz,
    Dbza,
    Dbz2,
}

fn patch_be_u16(rom: &mut [u8], byte_offset: usize, val: u16) {
    if byte_offset + 2 <= rom.len() {
        let [hi, lo] = val.to_be_bytes();
        rom[byte_offset] = hi;
        rom[byte_offset + 1] = lo;
    }
}

/// Applies MAME `init_dbz` / `init_dbza` / `init_dbz2` mask/prog ROM self-test NOP patches.
fn apply_dbz_rom_patches(rom: &mut [u8], variant: DbzVariant) {
    match variant {
        DbzVariant::Dbz => {
            patch_be_u16(rom, 0x076C, 0x007F);
            for off in [
                0x07B0, 0x07B2, 0x07B4, 0x07B6, // tile ROM test 1
                0x07C0, 0x07C2, 0x07C4, 0x07C6, // tile ROM test 2
                0x09A8, 0x09AA, 0x09AC, 0x09AE, // PSAC2 ROM test A
                0x09EA, 0x09EC, 0x09EE, 0x09F0, // PSAC2 ROM test B
                0x080C, 0x080E, 0x0810, // prog ROM test
            ] {
                patch_be_u16(rom, off, 0x4E71);
            }
        }
        DbzVariant::Dbza => {
            for off in [
                0x078C, 0x078E, 0x0790, 0x0792, // tile ROM test
                0x0982, 0x0984, 0x0986, 0x0988, // PSAC2 ROM test A
                0x098A, 0x098C, 0x098E, 0x0990, // PSAC2 ROM test B
            ] {
                patch_be_u16(rom, off, 0x4E71);
            }
        }
        DbzVariant::Dbz2 => {
            patch_be_u16(rom, 0x0A48, 0x007F);
            for off in [
                0x0A88, 0x0A8A, 0x0A8C, 0x0A8E, // tile ROM test 1
                0x0A98, 0x0A9A, 0x0A9C, 0x0A9E, // tile ROM test 2
                0x0C66, 0x0C68, 0x0C6A, // PSAC2 ROM test 0
                0x0C7C, 0x0C7E, 0x0C80, // PSAC2 ROM test 1
                0x0C9E, 0x0CA0, 0x0CA2, // PSAC2 ROM test 2
                0x0CB4, 0x0CB6, 0x0CB8, // PSAC2 ROM test 3
                0x0AE4, 0x0AE6, 0x0AE8, // prog ROM test
            ] {
                patch_be_u16(rom, off, 0x4E71);
            }
        }
    }
}

fn write_xrgb555_byte(pal: &mut KonamiPalette, offset: usize, val: u8) {
    if offset >= pal.ram.len() {
        return;
    }
    pal.ram[offset] = val;
    let idx = offset >> 1;
    let base = idx << 1;
    let word = u16::from_be_bytes([pal.ram[base], pal.ram[base + 1]]);
    pal.rgba[idx] = decode_xrgb555(word);
}

fn rebuild_xrgb555_palette(pal: &mut KonamiPalette) {
    for (idx, dst) in pal.rgba.iter_mut().enumerate() {
        let base = idx << 1;
        let word = u16::from_be_bytes([pal.ram[base], pal.ram[base + 1]]);
        *dst = decode_xrgb555(word);
    }
}

fn scale_cycles(base: f64, speed_pct: u32) -> f64 {
    let pct = speed_pct.clamp(25, 400);
    base * f64::from(pct) / 100.0
}

struct DbzBoard {
    // Immutable ROMs and decoded graphics
    main_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    tile_rom: Vec<u8>,
    sprite_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    tile_gfx: GfxBank,
    sprite_gfx: GfxBank,
    roz_gfx: [GfxBank; 2],
    variant: DbzVariant,

    // Main RAM & control
    work_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    bg_videoram: [Vec<u16>; 2],
    control: u16,
    irq2_asserted: bool,
    irq4_hold: bool,
    cur_scanline: i32,

    // Video ASICs & palette
    k056832: K056832,
    k053246: K053247,
    k053251: K053251,
    k053252: K053252,
    k053936: [K053936; 2],
    palette: KonamiPalette,

    // Sound subsystem
    sound_ram: [u8; 0x4000],
    sound_latch: u8,
    sound_nmi_pending: bool,
    ym2151: Ym2151,
    oki: Oki6295,
    sound_sync_cycle: u64,
    ym_cycle_accum: u64,
    oki_cycle_accum: u64,
    ym_buf: Vec<i16>,
    oki_buf: Vec<i16>,
    render_audio: bool,

    // Inputs & DIPs
    port_p1_p2: u16,
    port_sys_dsw1: u16,
    dsw1_high: u8,
    dsw2: u8,
}

impl DbzBoard {
    fn k056832_rom_word_8000_r(&self, word_offset: usize) -> u16 {
        if self.tile_rom.len() < 3 {
            return 0;
        }
        let addr = (0x8000 * self.k056832.cur_gfx_banks + 2 * word_offset) % self.tile_rom.len();
        let hi = self.tile_rom[addr];
        let lo = self.tile_rom[(addr + 2) % self.tile_rom.len()];
        u16::from_be_bytes([hi, lo])
    }

    fn write_control(&mut self, data: u16, mem_mask: u16) {
        self.control = (self.control & !mem_mask) | (data & mem_mask);
        self.k053246.set_objcha((self.control & 0x0400) != 0);
    }

    fn sync_audio(&mut self, z80_cycle: u64) {
        if z80_cycle <= self.sound_sync_cycle {
            return;
        }
        let delta = z80_cycle - self.sound_sync_cycle;
        self.sound_sync_cycle = z80_cycle;

        self.ym_cycle_accum += delta;
        while self.ym_cycle_accum >= Z80_CYCLES_PER_YM_SAMPLE {
            self.ym_cycle_accum -= Z80_CYCLES_PER_YM_SAMPLE;
            let (l, r) = self.ym2151.step_sample();
            if self.render_audio {
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        }

        self.oki_cycle_accum += delta;
        while self.oki_cycle_accum >= Z80_CYCLES_PER_OKI_SAMPLE {
            self.oki_cycle_accum -= Z80_CYCLES_PER_OKI_SAMPLE;
            let s = self.oki.step_sample(&self.oki_rom);
            if self.render_audio {
                self.oki_buf.push(s);
            }
        }
    }

    fn read_u16_internal(&mut self, addr: u32) -> u16 {
        let a = (addr & 0x00FF_FFFF) as usize;
        match a {
            0x000000..=0x0FFFFF => {
                if a + 1 < self.main_rom.len() {
                    u16::from_be_bytes([self.main_rom[a], self.main_rom[a + 1]])
                } else {
                    0
                }
            }
            0x480000..=0x48FFFF => {
                let off = a - 0x480000;
                u16::from_be_bytes([self.work_ram[off], self.work_ram[off + 1]])
            }
            0x490000..=0x493FFF => self.k056832.ram_word_r((a & 0x1FFF) >> 1),
            0x498000..=0x49FFFF => self.k056832_rom_word_8000_r((a - 0x498000) >> 1),
            0x4A0000..=0x4A0FFF => self.k053246.ram_word_r((a & 0x0FFF) >> 1),
            0x4A1000..=0x4A3FFF => {
                let off = a - 0x4A1000;
                u16::from_be_bytes([self.extra_ram[off], self.extra_ram[off + 1]])
            }
            0x4A8000..=0x4ABFFF => self.palette.read_u16((a - 0x4A8000) >> 1),
            0x4C0000..=0x4C0001 => {
                let hi = self.k053246.k053246_r(0, &self.sprite_rom);
                let lo = self.k053246.k053246_r(1, &self.sprite_rom);
                u16::from_be_bytes([hi, lo])
            }
            0x4E0000..=0x4E0001 => self.port_p1_p2,
            0x4E0002..=0x4E0003 => self.port_sys_dsw1,
            0x4E4000..=0x4E4001 => u16::from_be_bytes([self.dsw2, self.dsw2]),
            0x4F8000..=0x4F801F => {
                let reg = (a & 0x1F) >> 1;
                u16::from(self.k053252.read(reg, self.cur_scanline)) << 8
            }
            0x500000..=0x501FFF => self.bg_videoram[1][(a - 0x500000) >> 1],
            0x508000..=0x509FFF => self.bg_videoram[0][(a - 0x508000) >> 1],
            0x510000..=0x513FFF => self.k053936[0].linectrl_r((a - 0x510000) >> 1),
            0x518000..=0x51BFFF => self.k053936[1].linectrl_r((a - 0x518000) >> 1),
            0x600000..=0x7FFFFF => 0,
            _ => 0,
        }
    }

    fn write_u16_masked(&mut self, addr: u32, data: u16, mask: u16) {
        let a = (addr & 0x00FF_FFFE) as usize;
        match a {
            0x480000..=0x48FFFF => {
                let off = a - 0x480000;
                if (mask & 0xFF00) != 0 {
                    self.work_ram[off] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.work_ram[off + 1] = data as u8;
                }
            }
            0x490000..=0x493FFF => self.k056832.ram_word_w((a & 0x1FFF) >> 1, data, mask),
            0x4A0000..=0x4A0FFF => self.k053246.ram_word_w((a & 0x0FFF) >> 1, data, mask),
            0x4A1000..=0x4A3FFF => {
                let off = a - 0x4A1000;
                if (mask & 0xFF00) != 0 {
                    self.extra_ram[off] = (data >> 8) as u8;
                }
                if (mask & 0x00FF) != 0 {
                    self.extra_ram[off + 1] = data as u8;
                }
            }
            0x4A8000..=0x4ABFFF => {
                let off = a - 0x4A8000;
                if (mask & 0xFF00) != 0 {
                    write_xrgb555_byte(&mut self.palette, off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    write_xrgb555_byte(&mut self.palette, off + 1, data as u8);
                }
            }
            0x4C0000..=0x4C0007 | 0x4C4000..=0x4C4007 => {
                let off = a & 7;
                if (mask & 0xFF00) != 0 {
                    self.k053246.k053246_w(off, (data >> 8) as u8);
                }
                if (mask & 0x00FF) != 0 {
                    self.k053246.k053246_w((off + 1) & 7, data as u8);
                }
            }
            0x4C8000..=0x4C8007 => self.k056832.b_word_w((a & 7) >> 1, data, mask),
            0x4CC000..=0x4CC03F => self.k056832.word_w((a & 0x3F) >> 1, data, mask),
            0x4D0000..=0x4D001F => self.k053936[0].ctrl_w((a & 0x1F) >> 1, data, mask),
            0x4D4000..=0x4D401F => self.k053936[1].ctrl_w((a & 0x1F) >> 1, data, mask),
            0x4EC000..=0x4EC001 => self.write_control(data, mask),
            0x4F0000..=0x4F0001 => {
                if (mask & 0xFF00) != 0 {
                    self.sound_latch = (data >> 8) as u8;
                }
            }
            0x4F4000..=0x4F4001 => {
                self.sound_nmi_pending = true;
            }
            0x4F8000..=0x4F801F => {
                if (mask & 0xFF00) != 0 {
                    let reg = (a & 0x1F) >> 1;
                    self.k053252.write(reg, (data >> 8) as u8);
                    if self.k053252.take_int1_ack() {
                        self.irq2_asserted = false;
                    }
                }
            }
            0x4FC000..=0x4FC01F => {
                if (mask & 0x00FF) != 0 {
                    let reg = (a & 0x1F) >> 1;
                    self.k053251.write(reg, (data & 0xFF) as u8);
                }
            }
            0x500000..=0x501FFF => {
                let idx = (a - 0x500000) >> 1;
                let slot = &mut self.bg_videoram[1][idx];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x508000..=0x509FFF => {
                let idx = (a - 0x508000) >> 1;
                let slot = &mut self.bg_videoram[0][idx];
                *slot = (*slot & !mask) | (data & mask);
            }
            0x510000..=0x513FFF => self.k053936[0].linectrl_w((a - 0x510000) >> 1, data, mask),
            0x518000..=0x51BFFF => self.k053936[1].linectrl_w((a - 0x518000) >> 1, data, mask),
            _ => {}
        }
    }
}

struct DbzMainBus<'a> {
    board: &'a mut DbzBoard,
}

impl M68kBus for DbzMainBus<'_> {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let a = (addr & 0x00FF_FFFF) as usize;
        if a <= 0x0FFFFF {
            return self.board.main_rom.get(a).copied().unwrap_or(0);
        }
        if (0x480000..=0x48FFFF).contains(&a) {
            return self.board.work_ram[a - 0x480000];
        }
        if (0x4A1000..=0x4A3FFF).contains(&a) {
            return self.board.extra_ram[a - 0x4A1000];
        }
        if (0x4C0000..=0x4C0001).contains(&a) {
            return self.board.k053246.k053246_r(a & 1, &self.board.sprite_rom);
        }
        if (0x4E4000..=0x4E4001).contains(&a) {
            return self.board.dsw2;
        }
        let w = self.board.read_u16_internal(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.board.read_u16_internal(addr & !1)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.board.write_u16_masked(addr, u16::from(val) << 8, 0xFF00);
        } else {
            self.board.write_u16_masked(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.board.write_u16_masked(addr & !1, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        if self.board.irq4_hold {
            4
        } else if self.board.irq2_asserted {
            2
        } else {
            0
        }
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.irq4_hold || self.board.irq2_asserted { at } else { u64::MAX }
    }

    fn acknowledge_interrupt(&mut self, level: u8, _at: u64) -> Option<u8> {
        if level == 4 {
            self.board.irq4_hold = false;
        }
        None
    }

    fn write_may_affect_ipl(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        (0x4F8000..=0x4F801F).contains(&a)
    }

    fn read_is_pure(&self, addr: u32) -> bool {
        let a = addr & 0x00FF_FFFF;
        a <= 0x0FFFFF || (0x480000..=0x48FFFF).contains(&a) || (0x4A1000..=0x4A3FFF).contains(&a)
    }
}

struct DbzSoundBus<'a> {
    board: &'a mut DbzBoard,
}

impl Z80Bus for DbzSoundBus<'_> {
    fn read(&mut self, address: u16, at: u64) -> u8 {
        match address {
            0x0000..=0x7FFF => self.board.sound_rom.get(usize::from(address)).copied().unwrap_or(0),
            0x8000..=0xBFFF => self.board.sound_ram[usize::from(address - 0x8000)],
            0xC000..=0xC001 => {
                self.board.sync_audio(at);
                self.board.ym2151.read_port((address & 1) as u8)
            }
            0xD000..=0xD002 => {
                self.board.sync_audio(at);
                self.board.oki.read_status()
            }
            0xE000 => self.board.sound_latch,
            _ => 0xFF,
        }
    }

    fn write(&mut self, address: u16, value: u8, at: u64) {
        match address {
            0x8000..=0xBFFF => self.board.sound_ram[usize::from(address - 0x8000)] = value,
            0xC000..=0xC001 => {
                self.board.sync_audio(at);
                self.board.ym2151.write_port((address & 1) as u8, value);
            }
            0xD000..=0xD002 => {
                self.board.sync_audio(at);
                self.board.oki.write(value, &self.board.oki_rom);
            }
            _ => {}
        }
    }

    fn input(&mut self, _port: u16, _at: u64) -> u8 {
        0xFF
    }

    fn output(&mut self, _port: u16, _value: u8, _at: u64) -> u32 {
        // Port 0x00 is NMI ack (no-op; NMI is edge-latched).
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.board.sync_audio(at);
        self.board.ym2151.irq()
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.board.ym2151.irq() {
            return at;
        }
        // Check whether YM2151 Timer A or Timer B IRQ is enabled (timer_ctrl bits 2..3).
        if (self.board.ym2151.timer_ctrl & 0x0C) == 0 {
            return u64::MAX;
        }
        let rem = Z80_CYCLES_PER_YM_SAMPLE
            .saturating_sub(self.board.ym_cycle_accum % Z80_CYCLES_PER_YM_SAMPLE);
        self.board.sound_sync_cycle.saturating_add(rem).max(at)
    }

    fn nmi(&mut self, _at: u64) -> bool {
        if self.board.sound_nmi_pending {
            self.board.sound_nmi_pending = false;
            true
        } else {
            false
        }
    }

    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.board.sound_nmi_pending { at } else { u64::MAX }
    }
}

/// Banpresto / Konami Dragon Ball Z (`dbz`, `dbza`, `dbz2`) arcade board driver.
pub struct DbzDriver {
    desc: &'static RomSetDesc,
    config: DriverConfig,
    main_cpu: M68kCpu,
    sound_cpu: Z80Cpu,
    board: DbzBoard,
    surface: KonamiSurface,
    mixer: AudioMixer,
    audio_out: Vec<i16>,
    main_cycle_frac: f64,
    sound_cycle_frac: f64,
    samples_per_frame_q16: u64,
    sample_frac_q16: u64,
    frame_number: u64,
}

impl DbzDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let mut main_rom = rom_set
            .region("maincpu")
            .ok_or_else(|| "missing required ROM region 'maincpu'".to_owned())?
            .to_vec();
        let sound_rom = rom_set
            .region("audiocpu")
            .ok_or_else(|| "missing required ROM region 'audiocpu'".to_owned())?
            .to_vec();
        let tile_rom = rom_set
            .region("k056832")
            .ok_or_else(|| "missing required ROM region 'k056832'".to_owned())?
            .to_vec();
        let s0 = rom_set
            .region("k053246_0")
            .ok_or_else(|| "missing required ROM region 'k053246_0'".to_owned())?;
        let s1 = rom_set
            .region("k053246_1")
            .ok_or_else(|| "missing required ROM region 'k053246_1'".to_owned())?;
        let s2 = rom_set
            .region("k053246_2")
            .ok_or_else(|| "missing required ROM region 'k053246_2'".to_owned())?;
        let s3 = rom_set
            .region("k053246_3")
            .ok_or_else(|| "missing required ROM region 'k053246_3'".to_owned())?;
        let roz0 = rom_set
            .region("roztiles0")
            .ok_or_else(|| "missing required ROM region 'roztiles0'".to_owned())?;
        let roz1 = rom_set
            .region("roztiles1")
            .ok_or_else(|| "missing required ROM region 'roztiles1'".to_owned())?;
        let oki_rom = rom_set
            .region("oki")
            .ok_or_else(|| "missing required ROM region 'oki'".to_owned())?
            .to_vec();

        let variant = match rom_set.desc.shortname {
            "dbza" => DbzVariant::Dbza,
            "dbz2" => DbzVariant::Dbz2,
            _ => DbzVariant::Dbz,
        };
        apply_dbz_rom_patches(&mut main_rom, variant);

        let sprite_rom = interleave_64_word(s0, s1, s2, s3);
        let tile_gfx = GfxBank::decode_k056832(&tile_rom, K056832Bpp::Bpp4);
        let sprite_gfx = GfxBank::decode_k055673(&sprite_rom, K055673Layout::Normal4Bpp);
        let roz_gfx = [GfxBank::decode_k051316(roz0, 4), GfxBank::decode_k051316(roz1, 4)];

        let mut k056832 = K056832::new(tile_rom.len());
        k056832.keep_first_page_owner = true;
        if variant == DbzVariant::Dbz {
            k056832.set_layer_offs(0, -34, -16);
        } else {
            k056832.set_layer_offs(0, -35, -16);
        }
        k056832.set_layer_offs(1, -31, -16);
        k056832.set_layer_offs(3, -31, -16);

        let mut psac0 = K053936::new(-46, -16);
        psac0.wrap = true;
        let mut psac1 = K053936::new(-46, -16);
        psac1.wrap = true;

        let (dsw1_high, dsw2) = Self::compute_dips(config, variant);

        let board = DbzBoard {
            main_rom,
            sound_rom,
            tile_rom,
            sprite_rom,
            oki_rom,
            tile_gfx,
            sprite_gfx,
            roz_gfx,
            variant,
            work_ram: vec![0; 0x10000],
            extra_ram: vec![0; 0x3000],
            bg_videoram: [vec![0; 0x1000], vec![0; 0x1000]],
            control: 0,
            irq2_asserted: false,
            irq4_hold: false,
            cur_scanline: 0,
            k056832,
            k053246: K053247::new(4, -87, 32),
            k053251: K053251::new(),
            k053252: K053252::new(),
            k053936: [psac0, psac1],
            palette: KonamiPalette::new(8192, KonamiPalFormat::Xbgr555Be),
            sound_ram: [0; 0x4000],
            sound_latch: 0,
            sound_nmi_pending: false,
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            sound_sync_cycle: 0,
            ym_cycle_accum: 0,
            oki_cycle_accum: 0,
            ym_buf: Vec::with_capacity(2560),
            oki_buf: Vec::with_capacity(512),
            render_audio: true,
            port_p1_p2: 0xFFFF,
            port_sys_dsw1: (u16::from(dsw1_high) << 8) | 0x00FF,
            dsw1_high,
            dsw2,
        };

        let samples_per_frame_q16 =
            ((f64::from(DEFAULT_SAMPLE_RATE) / REFRESH_HZ) * 65536.0).round() as u64;

        let mut drv = Self {
            desc: rom_set.desc,
            config: *config,
            main_cpu: M68kCpu::new(),
            sound_cpu: crate::z80::power_on(),
            board,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::with_capacity(2048),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();
        Ok(drv)
    }

    fn compute_dips(config: &DriverConfig, variant: DbzVariant) -> (u8, u8) {
        let mut dsw1 = if config.dip_a != 0 {
            config.dip_a
        } else {
            match variant {
                // SW1: Normal (0x03), English (0x00), Flip Off (0x08), Demo On (0x10),
                // Service Off (0x20), Unused (0x40), Mask ROM Test Off (0x00)
                DbzVariant::Dbz => 0x7B,
                // dbza has bit 7 (0x80) high by default
                DbzVariant::Dbza => 0xFB,
                // dbz2: Normal (0x03), Flip Off (0x04), Demo On (0x08), Level Sel Off (0x10),
                // Service Off (0x20), English (0x00), Mask ROM Test Off (0x00)
                DbzVariant::Dbz2 => 0x3F,
            }
        };

        // Apply difficulty override if set.
        if config.dip_a == 0 {
            let diff_bits: Option<u8> = match config.difficulty {
                Difficulty::Default => None,
                Difficulty::Easiest | Difficulty::Easy => Some(0x01),
                Difficulty::Normal => Some(0x03),
                Difficulty::Hard => Some(0x02),
                Difficulty::Hardest => Some(0x00),
            };
            if let Some(bits) = diff_bits {
                dsw1 = (dsw1 & !0x03) | bits;
            }
            // Region -> Language switch
            let japan = matches!(config.region, Region::Japan);
            if japan {
                match variant {
                    DbzVariant::Dbz | DbzVariant::Dbza => dsw1 |= 0x04,
                    DbzVariant::Dbz2 => dsw1 |= 0x40,
                }
            }
        }

        let mut dsw2 = if config.dip_b != 0 { config.dip_b } else { 0xFF };
        if config.free_play {
            dsw2 &= 0xF0; // Coin A = 0x00 (Free Play)
        }
        (dsw1, dsw2)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let mut p1_p2 = 0xFFFFu16;
        let p1 = input.pads[0];
        let p2 = input.pads[1];

        if p1.has(ArcadePad::BTN3) {
            p1_p2 &= !0x0001;
        }
        if p1.has(ArcadePad::BTN2) {
            p1_p2 &= !0x0002;
        }
        if p1.has(ArcadePad::BTN1) {
            p1_p2 &= !0x0004;
        }
        if p1.has(ArcadePad::DOWN) {
            p1_p2 &= !0x0008;
        }
        if p1.has(ArcadePad::UP) {
            p1_p2 &= !0x0010;
        }
        if p1.has(ArcadePad::RIGHT) {
            p1_p2 &= !0x0020;
        }
        if p1.has(ArcadePad::LEFT) {
            p1_p2 &= !0x0040;
        }

        if p2.has(ArcadePad::BTN3) {
            p1_p2 &= !0x0100;
        }
        if p2.has(ArcadePad::BTN2) {
            p1_p2 &= !0x0200;
        }
        if p2.has(ArcadePad::BTN1) {
            p1_p2 &= !0x0400;
        }
        if p2.has(ArcadePad::DOWN) {
            p1_p2 &= !0x0800;
        }
        if p2.has(ArcadePad::UP) {
            p1_p2 &= !0x1000;
        }
        if p2.has(ArcadePad::RIGHT) {
            p1_p2 &= !0x2000;
        }
        if p2.has(ArcadePad::LEFT) {
            p1_p2 &= !0x4000;
        }
        self.board.port_p1_p2 = p1_p2;

        let mut sys = 0x00FFu16;
        if p2.has(ArcadePad::START) {
            sys &= !0x0001;
        }
        if p1.has(ArcadePad::START) {
            sys &= !0x0002;
        }
        if p1.has(ArcadePad::SERVICE) || p2.has(ArcadePad::SERVICE) {
            sys &= !0x0004;
        }
        if input.service_active || p1.has(ArcadePad::TEST) || p2.has(ArcadePad::TEST) {
            sys &= !0x0008;
        }
        if p2.has(ArcadePad::COIN) {
            sys &= !0x0010;
        }
        if p1.has(ArcadePad::COIN) {
            sys &= !0x0020;
        }
        if p2.has(ArcadePad::BTN4) {
            sys &= !0x0040;
        }
        if p1.has(ArcadePad::BTN4) {
            sys &= !0x0080;
        }

        let dsw1 = if input.dip_a != 0 { input.dip_a } else { self.board.dsw1_high };
        self.board.port_sys_dsw1 = (u16::from(dsw1) << 8) | sys;
        if input.dip_b != 0 {
            self.board.dsw2 = input.dip_b;
        }
    }

    fn render_video(&mut self) {
        const CI_MAP: [usize; 6] =
            [K053251::CI3, K053251::CI4, K053251::CI4, K053251::CI4, K053251::CI2, K053251::CI1];

        let sprite_colorbase = self.board.k053251.get_palette_index(K053251::CI0);
        let mut layer_colorbase = [0usize; 6];
        for (plane, &ci) in CI_MAP.iter().enumerate() {
            layer_colorbase[plane] = self.board.k053251.get_palette_index(ci);
        }

        let mut layers = [0i32, 1, 3, 4, 5];
        let mut layerpri = [
            i32::from(self.board.k053251.get_priority(K053251::CI3)),
            i32::from(self.board.k053251.get_priority(K053251::CI4)),
            i32::from(self.board.k053251.get_priority(K053251::CI0)),
            i32::from(self.board.k053251.get_priority(K053251::CI2)),
            i32::from(self.board.k053251.get_priority(K053251::CI1)),
        ];
        konami_sortlayers5(&mut layers, &mut layerpri);

        self.surface.clear([0, 0, 0, 0xFF]);
        let full_clip = self.surface.full_clip();

        for (plane, &layer_id) in layers.iter().enumerate() {
            let opaque = plane == 0;
            let prio_val = if plane == 0 { 0u8 } else { 1u8 << (plane - 1) };

            if layer_id == 4 || layer_id == 5 {
                // layer 4 -> k053936[1] with bg_videoram[0] & roztiles0 (colorbase[4])
                // layer 5 -> k053936[0] with bg_videoram[1] & roztiles1 (colorbase[5])
                let (psac_idx, bg_idx) =
                    if layer_id == 4 { (1usize, 0usize) } else { (0usize, 1usize) };
                let cb = layer_colorbase[4 + bg_idx] << 1;
                let bg_ram = &self.board.bg_videoram[bg_idx];
                let roz_gfx = &self.board.roz_gfx[bg_idx];
                let pal = &self.board.palette;
                self.board.k053936[psac_idx].zoom_draw(
                    &mut self.surface,
                    full_clip,
                    1024,
                    512,
                    prio_val,
                    0xFF,
                    |mx, my| {
                        let tile_index = ((my >> 4) << 6) | (mx >> 4);
                        let attr = bg_ram[tile_index * 2];
                        let code = usize::from(bg_ram[tile_index * 2 + 1] & 0x7FFF);
                        let color = usize::from(attr & 0x000F) + cb;
                        let flip_x = (attr & 0x0080) != 0;
                        let tile = roz_gfx.tile(code);
                        if tile.len() < 256 {
                            return None;
                        }
                        let tx = if flip_x { 15 - (mx & 15) } else { mx & 15 };
                        let ty = my & 15;
                        let pen = tile[ty * 16 + tx];
                        if pen == 0 && !opaque {
                            return None;
                        }
                        Some(pal.get(color * 16 + usize::from(pen)))
                    },
                );
            } else {
                let k_layer = layer_id as usize;
                self.board.k056832.draw_layer(
                    &mut self.surface,
                    k_layer,
                    &self.board.tile_gfx,
                    &self.board.palette,
                    opaque,
                    None,
                    prio_val,
                    0xFF,
                    |layer, code, raw_color, flip_x, flip_y, _attr| K056832Tile {
                        code,
                        color: (layer_colorbase[layer] << 1) + ((raw_color & 0x3C) >> 2),
                        flip_x,
                        flip_y,
                        category: 0,
                    },
                );
            }
        }

        // K053246 / K053247 4bpp sprites.
        self.board.k053246.draw_sprites(
            &mut self.surface,
            &self.board.sprite_gfx,
            &self.board.palette,
            |code, w6, _w7| {
                let pri = i32::from((w6 & 0x03C0) >> 5);
                let prio_mask = if pri <= layerpri[3] {
                    0xFF00
                } else if pri <= layerpri[2] {
                    0xFFF0
                } else if pri <= layerpri[1] {
                    0xFFFC
                } else {
                    0xFFFE
                };
                let color = (sprite_colorbase << 1) + usize::from(w6 & 0x001F);
                let shadow_preset = if (w6 & 0x0C00) != 0 { 1 } else { 0 };
                K053247Sprite::normal(code, color, prio_mask, shadow_preset)
            },
        );
    }
}

impl ArcadeDriver for DbzDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Banpresto / Konami DBZ: M68000 @ 16 MHz, Z80 @ 4 MHz, K056832, K053247, 2x K053936, K053251, K053252, YM2151, OKI6295"
            .to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        self.sample_frac_q16 += self.samples_per_frame_q16;
        let out_frames = (self.sample_frac_q16 >> 16) as usize;
        self.sample_frac_q16 &= 0xFFFF;

        self.board.render_audio = render_audio;
        self.board.ym_buf.clear();
        self.board.oki_buf.clear();
        if render_audio {
            self.mixer.begin_frame(out_frames);
        }

        let main_per_line = scale_cycles(
            M68K_CLOCK_HZ / REFRESH_HZ / (TOTAL_SCANLINES as f64),
            self.config.cpu_speed_percent,
        );
        let sound_per_line = Z80_CLOCK_HZ / REFRESH_HZ / (TOTAL_SCANLINES as f64);

        for scanline in 0..TOTAL_SCANLINES {
            self.board.cur_scanline = scanline as i32;

            if scanline == 0 && self.board.k053246.is_irq_enabled() {
                self.board.irq4_hold = true;
                self.main_cpu.invalidate_irq_cache();
            }
            if scanline == VBLANK_OUT_SCANLINE {
                self.board.irq2_asserted = true;
                self.main_cpu.invalidate_irq_cache();
            }

            // Step M68000 main CPU.
            self.main_cycle_frac += main_per_line;
            let m68k_budget = self.main_cycle_frac.floor() as u64;
            if m68k_budget > 0 {
                self.main_cycle_frac -= m68k_budget as f64;
                let target = self.main_cpu.cycles().saturating_add(m68k_budget);
                let mut bus = DbzMainBus { board: &mut self.board };
                self.main_cpu.run(&mut bus, target);
            }

            // Step Z80 sound CPU + YM2151 + OKI6295.
            self.sound_cycle_frac += sound_per_line;
            let z80_budget = self.sound_cycle_frac.floor() as u64;
            if z80_budget > 0 {
                self.sound_cycle_frac -= z80_budget as f64;
                let target = self.sound_cpu.cycles().saturating_add(z80_budget);
                let mut bus = DbzSoundBus { board: &mut self.board };
                self.sound_cpu.run(&mut bus, target);
                let end_cyc = self.sound_cpu.cycles();
                self.board.sync_audio(end_cyc);
            }
        }

        if render_video {
            self.render_video();
        }
        if render_audio {
            self.mixer.mix_resampled_stereo(&self.board.ym_buf, 640);
            self.mixer.mix_resampled_mono(&self.board.oki_buf, 640);
            self.audio_out.clear();
            self.audio_out.extend_from_slice(self.mixer.finish_frame(false));
        } else {
            self.audio_out.clear();
        }
        self.frame_number = self.frame_number.wrapping_add(1);
    }

    fn reset(&mut self) {
        self.board.work_ram.fill(0);
        self.board.extra_ram.fill(0);
        self.board.bg_videoram[0].fill(0);
        self.board.bg_videoram[1].fill(0);
        self.board.control = 0;
        self.board.irq2_asserted = false;
        self.board.irq4_hold = false;
        self.board.cur_scanline = 0;

        self.board.k056832.reset();
        self.board.k053246.reset();
        self.board.k053251.reset();
        self.board.k053252.reset();
        self.board.k053936[0].reset();
        self.board.k053936[1].reset();
        self.board.palette.reset();

        self.board.sound_ram.fill(0);
        self.board.sound_latch = 0;
        self.board.sound_nmi_pending = false;
        self.board.ym2151.reset();
        self.board.oki.reset();
        self.board.ym_cycle_accum = 0;
        self.board.oki_cycle_accum = 0;
        self.board.ym_buf.clear();
        self.board.oki_buf.clear();

        {
            let mut bus = DbzMainBus { board: &mut self.board };
            self.main_cpu.reset(&mut bus);
        }
        self.sound_cpu.reset();
        self.board.sound_sync_cycle = self.sound_cpu.cycles();

        self.mixer.reset();
        self.audio_out.clear();
        self.main_cycle_frac = 0.0;
        self.sound_cycle_frac = 0.0;
        self.sample_frac_q16 = 0;
        self.frame_number = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        self.surface.as_video_frame()
    }

    fn audio_samples(&self) -> &[i16] {
        &self.audio_out
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let (dsw1, dsw2) = Self::compute_dips(config, self.board.variant);
        self.board.dsw1_high = dsw1;
        self.board.dsw2 = dsw2;
    }

    fn fast_boot_frames(&self) -> usize {
        180
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"KDBZ", 1, |io, _| {
            self.main_cpu.state(io);
            self.sound_cpu.state(io);

            io.bytes(&mut self.board.work_ram);
            io.bytes(&mut self.board.extra_ram);
            state_u16_slice(io, &mut self.board.bg_videoram[0]);
            state_u16_slice(io, &mut self.board.bg_videoram[1]);
            self.board.control.state(io);
            self.board.irq2_asserted.state(io);
            self.board.irq4_hold.state(io);
            self.board.cur_scanline.state(io);

            self.board.k056832.state(io);
            self.board.k053246.state(io);
            self.board.k053251.state(io);
            self.board.k053252.state(io);
            self.board.k053936[0].state(io);
            self.board.k053936[1].state(io);
            self.board.palette.state(io);
            if io.loading() {
                rebuild_xrgb555_palette(&mut self.board.palette);
            }

            io.bytes(&mut self.board.sound_ram);
            self.board.sound_latch.state(io);
            self.board.sound_nmi_pending.state(io);
            self.board.ym2151.state(io);
            self.board.oki.state(io);
            self.board.sound_sync_cycle.state(io);
            self.board.ym_cycle_accum.state(io);
            self.board.oki_cycle_accum.state(io);

            self.board.port_p1_p2.state(io);
            self.board.port_sys_dsw1.state(io);
            self.board.dsw1_high.state(io);
            self.board.dsw2.state(io);

            self.mixer.state(io);
            self.main_cycle_frac.state(io);
            self.sound_cycle_frac.state(io);
            self.sample_frac_q16.state(io);
            self.frame_number.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.work_ram)
    }
}

/// Constructs a Banpresto / Konami Dragon Ball Z (`dbz`, `dbza`, `dbz2`) arcade board driver.
///
/// # Errors
/// Returns an error if any required ROM region is missing from `rom_set`.
pub fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DbzDriver::new(rom_set, config)?))
}

#[cfg(test)]
mod tests {
    use super::super::roms::DBZ_ROM_SETS;
    use super::*;

    fn make_synthetic_driver() -> DbzDriver {
        let mut main_rom = vec![0u8; 0x2000];
        // SSP = 0x0048FFFE, PC = 0x00000100 (BRA.S -2 = 0x60FE)
        main_rom[0..4].copy_from_slice(&0x0048_FFFEu32.to_be_bytes());
        main_rom[4..8].copy_from_slice(&0x0000_0100u32.to_be_bytes());
        main_rom[0x100] = 0x60;
        main_rom[0x101] = 0xFE;

        let mut psac0 = K053936::new(-46, -16);
        psac0.wrap = true;
        let mut psac1 = K053936::new(-46, -16);
        psac1.wrap = true;

        let board = DbzBoard {
            main_rom,
            sound_rom: vec![0x76u8; 0x8000],
            tile_rom: vec![0x11, 0x22, 0x33, 0x44],
            sprite_rom: vec![0u8; 0x400],
            oki_rom: vec![0u8; 0x400],
            tile_gfx: GfxBank::decode_k056832(&[0u8; 0x400], K056832Bpp::Bpp4),
            sprite_gfx: GfxBank::decode_k055673(&[0u8; 0x400], K055673Layout::Normal4Bpp),
            roz_gfx: [
                GfxBank::decode_k051316(&[0u8; 0x400], 4),
                GfxBank::decode_k051316(&[0u8; 0x400], 4),
            ],
            variant: DbzVariant::Dbz,
            work_ram: vec![0; 0x10000],
            extra_ram: vec![0; 0x3000],
            bg_videoram: [vec![0; 0x1000], vec![0; 0x1000]],
            control: 0,
            irq2_asserted: false,
            irq4_hold: false,
            cur_scanline: 0,
            k056832: K056832::new(0x4000),
            k053246: K053247::new(4, -87, 32),
            k053251: K053251::new(),
            k053252: K053252::new(),
            k053936: [psac0, psac1],
            palette: KonamiPalette::new(8192, KonamiPalFormat::Xbgr555Be),
            sound_ram: [0; 0x4000],
            sound_latch: 0,
            sound_nmi_pending: false,
            ym2151: Ym2151::new(),
            oki: Oki6295::new(true),
            sound_sync_cycle: 0,
            ym_cycle_accum: 0,
            oki_cycle_accum: 0,
            ym_buf: Vec::new(),
            oki_buf: Vec::new(),
            render_audio: false,
            port_p1_p2: 0xFFFF,
            port_sys_dsw1: 0x7BFF,
            dsw1_high: 0x7B,
            dsw2: 0xFF,
        };

        let mut drv = DbzDriver {
            desc: DBZ_ROM_SETS[0],
            config: DriverConfig::default(),
            main_cpu: M68kCpu::new(),
            sound_cpu: crate::z80::power_on(),
            board,
            surface: KonamiSurface::new(SCREEN_W, SCREEN_H, 0, 0),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_out: Vec::new(),
            main_cycle_frac: 0.0,
            sound_cycle_frac: 0.0,
            samples_per_frame_q16: 52_551_680,
            sample_frac_q16: 0,
            frame_number: 0,
        };
        drv.reset();
        drv
    }

    #[test]
    fn xrgb555_palette_k053252_irq2_ack_and_savestate_work() {
        let mut drv = make_synthetic_driver();
        drv.board.irq2_asserted = true;

        {
            let mut bus = DbzMainBus { board: &mut drv.board };
            // Pure red in xRGB555 = 0x7C00 (bits 14..10 = 31)
            bus.write_word(0x4A8002, 0x7C00, 0);
            // Acknowledge INT1 on K053252 (reg 0x0E at 0x4F801C upper byte)
            bus.write_byte(0x4F801C, 0x00, 0);
        }
        assert_eq!(drv.board.palette.get(1), [255, 0, 0, 255]);
        assert!(!drv.board.irq2_asserted);

        let mut save_io = StateIo::save();
        drv.state(&mut save_io);
        let bytes = save_io.into_bytes();

        let mut restored = make_synthetic_driver();
        let mut load_io = StateIo::load(bytes);
        restored.state(&mut load_io);
        assert!(load_io.failed().is_none());
        // Must remain pure red (xRGB555), NOT swapped to blue (xBGR555)!
        assert_eq!(restored.board.palette.get(1), [255, 0, 0, 255]);
    }

    #[test]
    fn rom_patches_match_dbz_variants() {
        let mut rom = vec![0u8; 0x1000];
        apply_dbz_rom_patches(&mut rom, DbzVariant::Dbz);
        assert_eq!(u16::from_be_bytes([rom[0x076C], rom[0x076D]]), 0x007F);
        assert_eq!(u16::from_be_bytes([rom[0x07B0], rom[0x07B1]]), 0x4E71);
        assert_eq!(u16::from_be_bytes([rom[0x080C], rom[0x080D]]), 0x4E71);

        let mut rom2 = vec![0u8; 0x1000];
        apply_dbz_rom_patches(&mut rom2, DbzVariant::Dbz2);
        assert_eq!(u16::from_be_bytes([rom2[0x0A48], rom2[0x0A49]]), 0x007F);
        assert_eq!(u16::from_be_bytes([rom2[0x0CB8], rom2[0x0CB9]]), 0x4E71);
    }
}
