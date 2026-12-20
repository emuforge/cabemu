//! Technos Double Dragon (`technos_ddragon`) and China Gate (`technos_chinagat`)
//! arcade board drivers.
//!
//! Hardware architecture derived from audited MAME `mame0289` BSD-3-Clause sources:
//! - `src/mame/technos/ddragon.cpp`
//! - `src/mame/technos/ddragon_v.cpp`
//! - `src/mame/technos/ddragon.h`
//! - `src/mame/technos/chinagat.cpp`
//!
//! Covers:
//! - `technos_ddragon`: Double Dragon (HD6309E + HD63701Y0 + MC6809 + YM2151 + 2x MSM5205),
//!   bootlegs (HD6309 / MC6803 / 3x MC6809 sub/sound variants), Double Dragon II (HD6309E +
//!   Z80 sub + Z80 sound + YM2151 + OKI6295), Dark Tower / Thunder Strike / Dangerous Dungeons
//!   (MC68705P3 protection MCU), and Toffy / Super Toffy (bitswap decryption, single-CPU).
//! - `technos_chinagat`: China Gate / Sai Yu Gou Ma Roku (dual HD6309 + Z80 + YM2151 + OKI6295,
//!   plus bootleg i8748+MSM5205 and dual-YM2203 sound variants).
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, MSM5205, MSM6295, YM2151, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_hd6309::{Bus as Hd6309Bus, Cpu as Hd6309Cpu};
use forge_m6800::{Bus as M6800Bus, Cpu as M6800Cpu, Variant as M6800Variant};
use forge_m6805::{Bus as M6805Bus, Cpu as M6805Cpu, Model as M6805Model, port as m6805_port};
use forge_m6809::{Bus as M6809Bus, Cpu as M6809Cpu};
use forge_mcs48::{Bus as Mcs48Bus, Cpu as Mcs48Cpu, Model as Mcs48Model};
use forge_msm5205::Msm5205;
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_ym2151::Ym2151;
use forge_ym2203::Ym2203;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::common::{
    GfxLayout, SoundLatch, blit_tile, decode_gfx, player_dirs, state_palette, technos_444_bgr,
};
use super::ddragon_roms;
use crate::registry::DriverFactory;
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

/// Driver ID for Double Dragon / Double Dragon II / Dark Tower / Toffy boards.
pub const DRIVER_ID_DDRAGON: &str = "technos_ddragon";

/// Driver ID for China Gate / Sai Yu Gou Ma Roku boards.
pub const DRIVER_ID_CHINAGAT: &str = "technos_chinagat";

const SCREEN_W: usize = 256;
const SCREEN_H: usize = 240;
const TOTAL_SCANLINES: usize = 272;
const SLICES_PER_LINE: usize = 4;

const MAIN_XTAL_HZ: u64 = 12_000_000;
const SOUND_XTAL_HZ: u64 = 3_579_545;
const PIXEL_CLOCK_HZ: u64 = MAIN_XTAL_HZ / 2;
const CYCLES_PER_FRAME_NUM: u64 = 384 * 272;

const FRAME_RATE_HZ: f64 = PIXEL_CLOCK_HZ as f64 / CYCLES_PER_FRAME_NUM as f64;
const AUDIO_FRAMES_PER_VIDEO_FRAME: usize = 768; // ~44100 / 57.445

const CHAR_LAYOUT: GfxLayout<'static> = GfxLayout {
    width: 8,
    height: 8,
    plane_offsets: &[0, 2, 4, 6],
    x_offsets: &[1, 0, 65, 64, 129, 128, 193, 192],
    y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56],
    char_increment: 32 * 8,
};

fn decode_tile_16x16(rom: &[u8]) -> (Vec<u8>, usize) {
    let half_bits = (rom.len() / 2) * 8;
    let layout = GfxLayout {
        width: 16,
        height: 16,
        plane_offsets: &[half_bits, half_bits + 4, 0, 4],
        x_offsets: &[
            3,
            2,
            1,
            0,
            16 * 8 + 3,
            16 * 8 + 2,
            16 * 8 + 1,
            16 * 8,
            32 * 8 + 3,
            32 * 8 + 2,
            32 * 8 + 1,
            32 * 8,
            48 * 8 + 3,
            48 * 8 + 2,
            48 * 8 + 1,
            48 * 8,
        ],
        y_offsets: &[0, 8, 16, 24, 32, 40, 48, 56, 64, 72, 80, 88, 96, 104, 112, 120],
        char_increment: 64 * 8,
    };
    decode_gfx(rom, &layout)
}

#[inline]
const fn scanline_to_vcount(scanline: usize) -> u32 {
    let v = scanline as u32 + 8;
    if v < 0x100 { v } else { (v - 0x18) | 0x100 }
}

#[allow(clippy::too_many_arguments)]
#[inline]
const fn bitswap8(val: u8, b7: u8, b6: u8, b5: u8, b4: u8, b3: u8, b2: u8, b1: u8, b0: u8) -> u8 {
    (((val >> b7) & 1) << 7)
        | (((val >> b6) & 1) << 6)
        | (((val >> b5) & 1) << 5)
        | (((val >> b4) & 1) << 4)
        | (((val >> b3) & 1) << 3)
        | (((val >> b2) & 1) << 2)
        | (((val >> b1) & 1) << 1)
        | ((val >> b0) & 1)
}

/// Returns all driver factories for Double Dragon and China Gate boards.
#[must_use]
pub fn drivers() -> &'static [DriverFactory] {
    static DRIVERS: [DriverFactory; 2] = [
        DriverFactory {
            driver_id: DRIVER_ID_DDRAGON,
            family_name: "Technos Double Dragon (HD6309 + Sub/MCU + YM2151 + ADPCM/OKI)",
            create: create_ddragon_driver,
        },
        DriverFactory {
            driver_id: DRIVER_ID_CHINAGAT,
            family_name: "Technos China Gate (Dual HD6309 + Z80 + YM2151 + OKI6295)",
            create: create_chinagat_driver,
        },
    ];
    &DRIVERS
}

/// Returns all static ROM set descriptors for Double Dragon and China Gate boards.
#[must_use]
pub fn rom_sets() -> Vec<&'static RomSetDesc> {
    ddragon_roms::ROM_SETS.to_vec()
}

// ============================================================================
// Double Dragon family (`technos_ddragon`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DdragonVariant {
    /// Original Double Dragon (HD6309E + HD63701Y0 + MC6809 + YM2151 + 2x MSM5205).
    Ddragon,
    /// Bootleg with HD6309E sub CPU (`ddragonbl`).
    DdragonBl,
    /// Bootleg with MC6803 sub CPU (`ddragonbla`).
    DdragonBla,
    /// Bootleg with 3x MC6809E (`ddragon6809*`).
    Ddragon6809,
    /// Double Dragon II (HD6309E + Z80 sub + Z80 sound + YM2151 + OKI6295).
    Ddragon2,
    /// Dark Tower / Thunder Strike / Dangerous Dungeons (MC68705P3 MCU in bank 4).
    Darktowr,
    /// Toffy / Super Toffy (no sub CPU, no ADPCM, simplified bankswitch).
    Toffy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DdragonDipProfile {
    Ddragon,
    Ddragon2,
    Tstrike,
    Ddungeon,
    Darktowr,
    Toffy,
}

fn ddragon_variant_for(shortname: &str) -> (DdragonVariant, DdragonDipProfile, bool) {
    match shortname {
        "ddragonbl" => (DdragonVariant::DdragonBl, DdragonDipProfile::Ddragon, false),
        "ddragonbla" => (DdragonVariant::DdragonBla, DdragonDipProfile::Ddragon, false),
        "ddragon6809" | "ddragon6809a" | "ddragon6809b" | "ddragon6809c" => {
            (DdragonVariant::Ddragon6809, DdragonDipProfile::Ddragon, false)
        }
        "ddragon2" | "ddragon2u" | "ddragon2j" | "ddragon2bl" => {
            (DdragonVariant::Ddragon2, DdragonDipProfile::Ddragon2, false)
        }
        "tstrike" | "tstrikea" => (DdragonVariant::Darktowr, DdragonDipProfile::Tstrike, false),
        "ddungeon" | "ddungeone" => (DdragonVariant::Darktowr, DdragonDipProfile::Ddungeon, false),
        "darktowr" => (DdragonVariant::Darktowr, DdragonDipProfile::Darktowr, false),
        "toffy" | "stoffy" | "stoffyu" => (DdragonVariant::Toffy, DdragonDipProfile::Toffy, true),
        "toffya" => (DdragonVariant::Toffy, DdragonDipProfile::Toffy, false),
        _ => (DdragonVariant::Ddragon, DdragonDipProfile::Ddragon, false),
    }
}

struct DdragonHw {
    variant: DdragonVariant,
    dip_profile: DdragonDipProfile,
    is_tstrike: bool,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    adpcm_rom: [Vec<u8>; 2],
    oki_rom: Vec<u8>,

    // Decoded GFX
    chars_gfx: Vec<u8>,
    chars_count: usize,
    sprites_gfx: Vec<u8>,
    sprites_count: usize,
    tiles_gfx: Vec<u8>,
    tiles_count: usize,

    // RAM
    main_ram: Vec<u8>, // 0x1800 bytes (0x1000 on DD1, 0x1800 on DD2)
    fg_ram: [u8; 0x0800],
    bg_ram: [u8; 0x0800],
    sprite_ram: [u8; 0x0800],
    com_ram: [u8; 0x0400], // 0x200 on DD1, 0x400 on DD2
    sub_ram: [u8; 0x1000], // HD63701Y0 256B internal RAM / 6803 / 6309 sub RAM
    sound_ram: [u8; 0x1000],
    pal_lo: [u8; 0x0200],
    pal_hi: [u8; 0x0200],
    palette: [[u8; 4]; 512],

    // Video registers
    scrollx_lo: u8,
    scrollx_hi: u8,
    scrolly_lo: u8,
    scrolly_hi: u8,
    flip_screen: bool,
    technos_video_hw: u8, // 0 = ddragon, 2 = ddragon2

    // Banking and sub CPU control
    main_bank: u8,
    sub_reset: bool,
    sub_halt: bool,
    sub_port_prev: u8,

    // Interrupt lines
    main_nmi: bool,
    main_firq: bool,
    main_irq: bool,
    sub_nmi: bool,
    sub_nmi_edge: bool,
    sound_latch: SoundLatch,
    sound_nmi_edge: bool,

    // Darktowr MC68705P3 protection MCU I/O
    mcu_port_a_out: u8,
    mcu_port_b_in: u8,
    main_pc_snapshot: u16,

    // Current frame input & scanline state
    input: FrameInput,
    vblank: bool,

    // Sound chips
    ym2151: Ym2151,
    ym2203: [Ym2203; 2],
    oki: Oki6295,
    adpcm: [Msm5205; 2],
    adpcm_pos: [u32; 2],
    adpcm_end: [u32; 2],
    adpcm_idle: [bool; 2],
    adpcm_data: [i16; 2],
}

impl DdragonHw {
    #[inline]
    const fn sub_suspended(&self) -> bool {
        matches!(self.variant, DdragonVariant::Toffy) || self.sub_reset || self.sub_halt
    }

    fn update_palette(&mut self, idx: usize) {
        if idx < 512 {
            self.palette[idx] = technos_444_bgr(self.pal_hi[idx], self.pal_lo[idx]);
        }
    }

    fn rebuild_palette(&mut self) {
        for i in 0..512 {
            self.update_palette(i);
        }
    }

    fn read_p1(&self) -> u8 {
        let pad = self.input.pads[0];
        let (up, down, left, right) = player_dirs(&self.input, 0);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if pad.has(ArcadePad::START) {
            v &= !0x40;
        }
        if self.input.pads[1].has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn read_p2(&self) -> u8 {
        let pad = self.input.pads[1];
        let (up, down, left, right) = player_dirs(&self.input, 1);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
            v &= !0x08;
        }
        if pad.has(ArcadePad::BTN1) {
            v &= !0x10;
        }
        if pad.has(ArcadePad::BTN2) {
            v &= !0x20;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x40;
        }
        if pad.has(ArcadePad::COIN) {
            v &= !0x80;
        }
        v
    }

    fn read_extra(&self) -> u8 {
        let mut v = 0xFFu8;
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x01;
        }
        if self.input.pads[0].has(ArcadePad::BTN3) {
            v &= !0x02;
        }
        if self.input.pads[1].has(ArcadePad::BTN3) {
            v &= !0x04;
        }
        // Bit 3: VBLANK (active high)
        if !self.vblank {
            v &= !0x08;
        }
        // Bit 4: subcpu_bus_free_r (IP_ACTIVE_LOW: 0 when sub CPU is suspended/free)
        if !matches!(self.variant, DdragonVariant::Toffy) && self.sub_suspended() {
            v &= !0x10;
        }
        v
    }

    fn read_dsw0(&self) -> u8 {
        if self.config.dip_a != 0 {
            return self.config.dip_a;
        }
        match self.dip_profile {
            DdragonDipProfile::Ddragon
            | DdragonDipProfile::Ddragon2
            | DdragonDipProfile::Tstrike => {
                0xFF // 1C_1C, Upright, Flip off
            }
            DdragonDipProfile::Ddungeon
            | DdragonDipProfile::Darktowr
            | DdragonDipProfile::Toffy => 0x00, // 1C_1C
        }
    }

    fn read_dsw1(&self) -> u8 {
        if self.config.dip_b != 0 {
            return self.config.dip_b;
        }
        let base = match self.dip_profile {
            DdragonDipProfile::Ddragon => 0xFF, // Medium, Demo sound on, 2 lives
            DdragonDipProfile::Ddragon2 => 0x96, // Hard/Normal, Demo sound on, 2 lives
            DdragonDipProfile::Tstrike => 0xFF,
            DdragonDipProfile::Ddungeon => 0x91, // 2 lives, Medium
            DdragonDipProfile::Darktowr => 0xFF,
            DdragonDipProfile::Toffy => 0x89, // 3 lives, Normal
        };
        match (self.dip_profile, self.config.difficulty) {
            (
                DdragonDipProfile::Ddragon | DdragonDipProfile::Ddragon2,
                Difficulty::Easiest | Difficulty::Easy,
            ) => (base & !0x03) | 0x01,
            (DdragonDipProfile::Ddragon | DdragonDipProfile::Ddragon2, Difficulty::Normal) => {
                (base & !0x03) | 0x03
            }
            (DdragonDipProfile::Ddragon | DdragonDipProfile::Ddragon2, Difficulty::Hard) => {
                (base & !0x03) | 0x02
            }
            (DdragonDipProfile::Ddragon | DdragonDipProfile::Ddragon2, Difficulty::Hardest) => {
                base & !0x03
            }
            _ => base,
        }
    }

    fn bankswitch_w(&mut self, data: u8) {
        self.scrollx_hi = data & 0x01;
        self.scrolly_hi = (data >> 1) & 0x01;
        match self.variant {
            DdragonVariant::Toffy => {
                self.main_bank = (data & 0x20) >> 5;
            }
            DdragonVariant::Darktowr => {
                self.sub_reset = (data & 0x08) == 0;
                self.sub_halt = (data & 0x10) != 0;
                self.main_bank = (data & 0xE0) >> 5;
            }
            _ => {
                self.flip_screen = (data & 0x04) == 0;
                self.sub_reset = (data & 0x08) == 0;
                self.sub_halt = (data & 0x10) != 0;
                self.main_bank = (data & 0xE0) >> 5;
            }
        }
    }

    fn interrupt_ack(&mut self, offset: u16, data: u8) {
        match offset {
            0 => self.main_nmi = false,
            1 => self.main_firq = false,
            2 => self.main_irq = false,
            3 => {
                self.sound_latch.write(data);
                if self.variant == DdragonVariant::Ddragon2 {
                    self.sound_nmi_edge = true;
                }
            }
            4 => {
                if !self.sub_nmi {
                    self.sub_nmi_edge = true;
                }
                self.sub_nmi = true;
            }
            _ => {}
        }
    }

    fn sub_port6_w(&mut self, data: u8) {
        if (data & 0x01) == 0 {
            self.sub_nmi = false;
        }
        if (self.sub_port_prev & 0x02) == 0 && (data & 0x02) != 0 {
            self.main_irq = true;
        }
        self.sub_port_prev = data;
    }

    fn ddragonbla_port_w(&mut self, data: u8) {
        if (data & 0x08) == 0 {
            self.sub_nmi = false;
        }
        if (self.sub_port_prev & 0x10) == 0 && (data & 0x10) != 0 {
            self.main_irq = true;
        }
        self.sub_port_prev = data;
    }

    fn adpcm_w(&mut self, offset: u16, data: u8) {
        let chip = (offset & 1) as usize;
        match offset >> 1 {
            3 => {
                self.adpcm_idle[chip] = true;
                self.adpcm[chip].set_reset(true);
            }
            2 => {
                self.adpcm_pos[chip] = u32::from(data & 0x7F) << 9;
            }
            1 => {
                self.adpcm_end[chip] = u32::from(data & 0x7F) << 9;
            }
            0 => {
                self.adpcm_idle[chip] = false;
                self.adpcm[chip].set_reset(false);
            }
            _ => {}
        }
    }

    fn step_adpcm_vck(&mut self, chip: usize) -> i16 {
        if !self.adpcm_idle[chip] {
            let pos = self.adpcm_pos[chip] as usize;
            let end = self.adpcm_end[chip] as usize;
            if pos >= end || pos >= self.adpcm_rom[chip].len() {
                self.adpcm_idle[chip] = true;
                self.adpcm[chip].set_reset(true);
            } else if self.adpcm_data[chip] >= 0 {
                self.adpcm[chip].write_data((self.adpcm_data[chip] as u8) & 0x0F);
                self.adpcm_data[chip] = -1;
            } else {
                let b = self.adpcm_rom[chip][pos];
                self.adpcm_pos[chip] += 1;
                self.adpcm_data[chip] = i16::from(b);
                self.adpcm[chip].write_data(b >> 4);
            }
        }
        self.adpcm[chip].step_vck()
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        if self.variant == DdragonVariant::Ddragon2 {
            return match addr {
                0x0000..=0x17FF => self.main_ram[usize::from(addr)],
                0x1800..=0x1FFF => self.fg_ram[usize::from(addr - 0x1800)],
                0x2000..=0x27FF => {
                    if self.sub_suspended() {
                        self.com_ram[usize::from(addr & 0x01FF)]
                    } else {
                        0xFF
                    }
                }
                0x2800..=0x2FFF => self.sprite_ram[usize::from(addr - 0x2800)],
                0x3000..=0x37FF => self.bg_ram[usize::from(addr - 0x3000)],
                0x3800 => self.read_p1(),
                0x3801 => self.read_p2(),
                0x3802 => self.read_extra(),
                0x3803 => self.read_dsw0(),
                0x3804 => self.read_dsw1(),
                0x380B..=0x380F => {
                    self.interrupt_ack(addr - 0x380B, 0xFF);
                    0xFF
                }
                0x3C00..=0x3DFF => self.pal_lo[usize::from(addr - 0x3C00)],
                0x3E00..=0x3FFF => self.pal_hi[usize::from(addr - 0x3E00)],
                0x4000..=0x7FFF => {
                    let off = 0x10000
                        + usize::from(self.main_bank & 0x07) * 0x4000
                        + usize::from(addr - 0x4000);
                    self.main_rom.get(off).copied().unwrap_or(0xFF)
                }
                0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
                _ => 0xFF,
            };
        }

        match addr {
            0x0000..=0x0FFF => self.main_ram[usize::from(addr)],
            0x1000..=0x11FF => self.pal_lo[usize::from(addr - 0x1000)],
            0x1200..=0x13FF => self.pal_hi[usize::from(addr - 0x1200)],
            0x1800..=0x1FFF => self.fg_ram[usize::from(addr - 0x1800)],
            0x2000..=0x27FF => {
                if self.sub_suspended() {
                    self.com_ram[usize::from(addr & 0x01FF)]
                } else {
                    0xFF
                }
            }
            0x2800..=0x2FFF => self.sprite_ram[usize::from(addr - 0x2800)],
            0x3000..=0x37FF => self.bg_ram[usize::from(addr - 0x3000)],
            0x3800 => self.read_p1(),
            0x3801 => self.read_p2(),
            0x3802 => self.read_extra(),
            0x3803 => self.read_dsw0(),
            0x3804 => self.read_dsw1(),
            0x380B..=0x380F => {
                self.interrupt_ack(addr - 0x380B, 0xFF);
                0xFF
            }
            0x4000..=0x7FFF => {
                let bank = usize::from(self.main_bank & 0x07);
                let off_in_bank = usize::from(addr - 0x4000);
                if self.variant == DdragonVariant::Darktowr && bank == 4 {
                    if self.is_tstrike {
                        // `main_pc_snapshot` captures PC before `LDA 1, X` executes
                        // (0x9ACC / 0x9AE2), whereas MAME observes the post-fetch PC
                        // (0x9ACE / 0x9AE4).
                        if self.main_pc_snapshot == 0x9ACC {
                            return 0x00;
                        }
                        if self.main_pc_snapshot == 0x9AE2 {
                            return 0x63;
                        }
                        return self.main_ram[0x0BE1];
                    }
                    if off_in_bank == 0x1401 || off_in_bank == 1 {
                        return self.mcu_port_a_out;
                    }
                    return 0xFF;
                }
                let off = 0x10000 + bank * 0x4000 + off_in_bank;
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        if self.variant == DdragonVariant::Ddragon2 {
            match addr {
                0x0000..=0x17FF => self.main_ram[usize::from(addr)] = val,
                0x1800..=0x1FFF => self.fg_ram[usize::from(addr - 0x1800)] = val,
                0x2000..=0x27FF => {
                    if self.sub_suspended() {
                        self.com_ram[usize::from(addr & 0x01FF)] = val;
                    }
                }
                0x2800..=0x2FFF => self.sprite_ram[usize::from(addr - 0x2800)] = val,
                0x3000..=0x37FF => self.bg_ram[usize::from(addr - 0x3000)] = val,
                0x3808 => self.bankswitch_w(val),
                0x3809 => self.scrollx_lo = val,
                0x380A => self.scrolly_lo = val,
                0x380B..=0x380F => self.interrupt_ack(addr - 0x380B, val),
                0x3C00..=0x3DFF => {
                    let idx = usize::from(addr - 0x3C00);
                    self.pal_lo[idx] = val;
                    self.update_palette(idx);
                }
                0x3E00..=0x3FFF => {
                    let idx = usize::from(addr - 0x3E00);
                    self.pal_hi[idx] = val;
                    self.update_palette(idx);
                }
                _ => {}
            }
            return;
        }

        match addr {
            0x0000..=0x0FFF => self.main_ram[usize::from(addr)] = val,
            0x1000..=0x11FF => {
                let idx = usize::from(addr - 0x1000);
                self.pal_lo[idx] = val;
                self.update_palette(idx);
            }
            0x1200..=0x13FF => {
                let idx = usize::from(addr - 0x1200);
                self.pal_hi[idx] = val;
                self.update_palette(idx);
            }
            0x1800..=0x1FFF => self.fg_ram[usize::from(addr - 0x1800)] = val,
            0x2000..=0x27FF => {
                if self.sub_suspended() {
                    self.com_ram[usize::from(addr & 0x01FF)] = val;
                }
            }
            0x2800..=0x2FFF => self.sprite_ram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x37FF => self.bg_ram[usize::from(addr - 0x3000)] = val,
            0x3808 => self.bankswitch_w(val),
            0x3809 => self.scrollx_lo = val,
            0x380A => self.scrolly_lo = val,
            0x380B..=0x380F => self.interrupt_ack(addr - 0x380B, val),
            0x4000..=0x7FFF
                if self.variant == DdragonVariant::Darktowr && (self.main_bank & 0x07) == 4 =>
            {
                let off = addr - 0x4000;
                if off == 0x1400 || off == 0 {
                    self.mcu_port_b_in = bitswap8(val, 0, 1, 2, 3, 4, 5, 6, 7);
                }
            }
            _ => {}
        }
    }

    fn render_scanline(&self, fb: &mut Framebuffer, scanline: usize) {
        if scanline >= SCREEN_H {
            return;
        }
        let scrollx = ((u32::from(self.scrollx_hi) << 8) | u32::from(self.scrollx_lo)) as i32;
        let scrolly = ((u32::from(self.scrolly_hi) << 8) | u32::from(self.scrolly_lo)) as i32;
        let rgba = fb.rgba_mut();
        let row_off = scanline * SCREEN_W * 4;

        // 1. Background 512x512 (32x32 tiles of 16x16), scrolldy = -8 => source_y = y + 8 + scrolly
        let sy_base = if self.flip_screen {
            (SCREEN_H as i32 - 1 - scanline as i32) + 8 + scrolly
        } else {
            scanline as i32 + 8 + scrolly
        };
        let bg_y = (sy_base & 0x1FF) as usize;
        let bg_tile_row = bg_y >> 4;
        let bg_py = bg_y & 0x0F;

        for sx in 0..SCREEN_W {
            let bx_base = if self.flip_screen {
                (SCREEN_W as i32 - 1 - sx as i32) + scrollx
            } else {
                sx as i32 + scrollx
            };
            let bg_x = (bx_base & 0x1FF) as usize;
            let bg_tile_col = bg_x >> 4;
            let bg_px = bg_x & 0x0F;

            // background_scan: (col & 0xf) | ((row & 0xf) << 4) | ((col & 0x10) << 4) | ((row & 0x10) << 5)
            let tile_index = (bg_tile_col & 0x0F)
                | ((bg_tile_row & 0x0F) << 4)
                | ((bg_tile_col & 0x10) << 4)
                | ((bg_tile_row & 0x10) << 5);
            let off = (tile_index << 1) & 0x07FE;
            let attr = self.bg_ram[off];
            let lo = self.bg_ram[off | 1];
            let code = usize::from(lo) | (usize::from(attr & 0x07) << 8);
            let color = usize::from((attr >> 3) & 0x07);
            let flipx = (attr & 0x40) != 0;
            let flipy = (attr & 0x80) != 0;

            let col = if self.tiles_count > 0 {
                let px = if flipx { 15 - bg_px } else { bg_px };
                let py = if flipy { 15 - bg_py } else { bg_py };
                let pen = self.tiles_gfx[(code % self.tiles_count) * 256 + py * 16 + px];
                let pal_idx = 256 + color * 16 + usize::from(pen);
                self.palette[pal_idx & 0x1FF]
            } else {
                [0, 0, 0, 0xFF]
            };
            let dst = row_off + sx * 4;
            rgba[dst..dst + 4].copy_from_slice(&col);
        }
    }

    fn render_sprites_and_fg(&self, fb: &mut Framebuffer) {
        // 2. Sprites (16x16 / 16x32 / 32x16 / 32x32, 5 bytes per entry)
        if self.sprites_count > 0 {
            let bytes = self.sprite_ram.len();
            let mut i = 0;
            while i + 4 < bytes {
                let attr = self.sprite_ram[i + 1];
                if (attr & 0x80) != 0 {
                    let mut sx =
                        240 - i32::from(self.sprite_ram[i + 4]) + (i32::from(attr & 2) << 7);
                    let mut sy = 232 - i32::from(self.sprite_ram[i]) + (i32::from(attr & 1) << 8);
                    let size = ((attr & 0x30) >> 4) as usize;
                    let mut flipx = (attr & 8) != 0;
                    let mut flipy = (attr & 4) != 0;
                    let mut dx = -16i32;
                    let mut dy = -16i32;

                    let (mut which, color) = if self.technos_video_hw == 2 {
                        let c = usize::from(self.sprite_ram[i + 2] >> 5);
                        let w = usize::from(self.sprite_ram[i + 3])
                            | (usize::from(self.sprite_ram[i + 2] & 0x1F) << 8);
                        (w, c)
                    } else {
                        let c = usize::from(self.sprite_ram[i + 2] >> 4);
                        let w = usize::from(self.sprite_ram[i + 3])
                            | (usize::from(self.sprite_ram[i + 2] & 0x0F) << 8);
                        (w, c)
                    };

                    if self.flip_screen {
                        sx = 240 - sx;
                        sy = 240 - 16 - sy;
                        flipx = !flipx;
                        flipy = !flipy;
                        dx = -dx;
                        dy = -dy;
                    }

                    which &= !size;
                    let color_base = 128 + (color & 0x07) * 16;

                    match size {
                        0 => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                        1 => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 1,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                        2 => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 2,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                        _ => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 1,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 2,
                                &self.palette,
                                color_base,
                                sx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 3,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                    }
                }
                i += 5;
            }
        }

        // 3. Foreground 8x8 tilemap (32x32, scrolldy = -8, transparent pen 0)
        if self.chars_count > 0 {
            let rgba = fb.rgba_mut();
            for sy in 0..SCREEN_H {
                let fy = if self.flip_screen {
                    ((SCREEN_H - 1 - sy) + 8) & 0xFF
                } else {
                    (sy + 8) & 0xFF
                };
                let tile_row = fy >> 3;
                let py = fy & 7;
                let dst_row = sy * SCREEN_W * 4;
                for sx in 0..SCREEN_W {
                    let fx = if self.flip_screen { SCREEN_W - 1 - sx } else { sx };
                    let tile_col = fx >> 3;
                    let px = fx & 7;
                    let off = ((tile_row * 32 + tile_col) << 1) & 0x07FE;
                    let attr = self.fg_ram[off];
                    let lo = self.fg_ram[off | 1];
                    let code = usize::from(lo) | (usize::from(attr & 0x07) << 8);
                    let color = usize::from(attr >> 5);
                    let pen = self.chars_gfx[(code % self.chars_count) * 64 + py * 8 + px];
                    if pen != 0 {
                        let col = self.palette[(color * 16 + usize::from(pen)) & 0x1FF];
                        let dst = dst_row + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }
    }
}

struct DdragonMainBus<'a>(&'a mut DdragonHw);
impl Hd6309Bus for DdragonMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}
impl M6809Bus for DdragonMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}

struct DdragonSub63701Bus<'a>(&'a mut DdragonHw);
impl M6800Bus for DdragonSub63701Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            // HD63701Y0 internal I/O ($0000..=$0027)
            0x0000..=0x0027 => self.0.sub_ram[usize::from(addr)],
            // HD63701Y0 256-byte internal RAM ($0040..=$013F)
            0x0040..=0x013F => self.0.sub_ram[usize::from(addr)],
            // Shared comram ($8000..=$81FF)
            0x8000..=0x81FF => self.0.com_ram[usize::from(addr - 0x8000)],
            // 16 KiB internal ROM ($C000..=$FFFF)
            0xC000..=0xFFFF => {
                let off = usize::from(addr - 0xC000);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0017 => {
                self.0.sub_ram[0x17] = val;
                self.0.sub_port6_w(val);
            }
            0x0000..=0x0027 | 0x0040..=0x013F => {
                self.0.sub_ram[usize::from(addr)] = val;
            }
            0x8000..=0x81FF => {
                self.0.com_ram[usize::from(addr - 0x8000)] = val;
            }
            _ => {}
        }
    }
}

struct DdragonSub6803Bus<'a>(&'a mut DdragonHw);
impl M6800Bus for DdragonSub6803Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0100..=0x0FFF => self.0.sub_ram[usize::from(addr)],
            0x8000..=0x81FF => self.0.com_ram[usize::from(addr - 0x8000)],
            0xC000..=0xFFFF => {
                let off = usize::from(addr);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0100..=0x0FFF => self.0.sub_ram[usize::from(addr)] = val,
            0x8000..=0x81FF => self.0.com_ram[usize::from(addr - 0x8000)] = val,
            _ => {}
        }
    }
    fn write_port(&mut self, port: u8, val: u8) {
        if port == 2 {
            self.0.ddragonbla_port_w(val);
        }
    }
}

struct DdragonSub6309Bus<'a>(&'a mut DdragonHw);
impl Hd6309Bus for DdragonSub6309Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0020..=0x0FFF => self.0.sub_ram[usize::from(addr)],
            0x8000..=0x81FF => self.0.com_ram[usize::from(addr - 0x8000)],
            0xC000..=0xFFFF => {
                let off = usize::from(addr);
                self.0.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0017 => self.0.sub_port6_w(val),
            0x0020..=0x0FFF => self.0.sub_ram[usize::from(addr)] = val,
            0x8000..=0x81FF => self.0.com_ram[usize::from(addr - 0x8000)] = val,
            _ => {}
        }
    }
}

struct DdragonSubZ80Bus<'a>(&'a mut DdragonHw);
impl Z80Bus for DdragonSubZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0xBFFF => self.0.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0xC000..=0xC3FF => self.0.com_ram[usize::from(addr - 0xC000)],
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0xC000..=0xC3FF => self.0.com_ram[usize::from(addr - 0xC000)] = val,
            0xD000 => self.0.sub_nmi = false,
            0xE000 => self.0.main_irq = true,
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

struct DdragonSound6809Bus<'a>(&'a mut DdragonHw);
impl M6809Bus for DdragonSound6809Bus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x0FFF => self.0.sound_ram[usize::from(addr)],
            0x1000 => self.0.sound_latch.read(),
            0x1800 => {
                (if self.0.adpcm_idle[0] { 1 } else { 0 })
                    | (if self.0.adpcm_idle[1] { 2 } else { 0 })
            }
            0x2800..=0x2801 => self.0.ym2151.read_port((addr & 1) as u8),
            0x8000..=0xFFFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x0FFF => self.0.sound_ram[usize::from(addr)] = val,
            0x2800..=0x2801 => self.0.ym2151.write_port((addr & 1) as u8, val),
            0x3800..=0x3807 => self.0.adpcm_w(addr - 0x3800, val),
            _ => {}
        }
    }
}

struct DdragonSoundZ80Bus<'a>(&'a mut DdragonHw);
impl Z80Bus for DdragonSoundZ80Bus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.0.sound_ram[usize::from(addr - 0x8000)],
            0x8800..=0x8801 => self.0.ym2151.read_port((addr & 1) as u8),
            0x9800 => self.0.oki.read_status(),
            0xA000 => self.0.sound_latch.read(),
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.0.sound_ram[usize::from(addr - 0x8000)] = val,
            0x8800..=0x8801 => self.0.ym2151.write_port((addr & 1) as u8, val),
            0x9800 => self.0.oki.write(val, &self.0.oki_rom),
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
        self.0.ym2151.irq()
    }
}

struct DarktowrMcuBus<'a>(&'a mut DdragonHw);
impl M6805Bus for DarktowrMcuBus<'_> {
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(address) & 0x07FF).copied().unwrap_or(0xFF)
    }
    fn read_port(&mut self, port: u8, _at: u64) -> u8 {
        match port {
            m6805_port::B => self.0.mcu_port_b_in,
            _ => 0xFF,
        }
    }
    fn write_port(&mut self, port: u8, value: u8, _ddr: u8, _at: u64) {
        if port == m6805_port::A {
            self.0.mcu_port_a_out = value;
        }
    }
}

/// Technos Double Dragon / Double Dragon II / Dark Tower / Toffy board driver.
pub struct DdragonDriver {
    desc: &'static RomSetDesc,
    main_hd6309: Hd6309Cpu,
    main_m6809: M6809Cpu,
    sub_m6800: M6800Cpu,
    sub_hd6309: Hd6309Cpu,
    sub_z80: Z80Cpu,
    sound_m6809: M6809Cpu,
    sound_z80: Z80Cpu,
    darktowr_mcu: M6805Cpu,
    sub_was_reset: bool,
    hw: DdragonHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    ym_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    ym_accum: u64,
    pcm_accum: u64,
}

fn create_ddragon_driver(
    loaded: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = loaded.desc;
    let (variant, dip_profile, encrypted_toffy) = ddragon_variant_for(desc.shortname);

    let mut main_rom = loaded.require_region("maincpu")?.to_vec();
    if desc.shortname == "ddragonbla"
        && let Some(split) = loaded.region("maincpu_split")
        && main_rom.len() >= 0x28000
        && split.len() >= 0x10000
    {
        main_rom[0x10000..0x18000].copy_from_slice(&split[0x0000..0x8000]);
        main_rom[0x20000..0x28000].copy_from_slice(&split[0x8000..0x10000]);
    }

    let sub_rom = loaded.region("sub").unwrap_or(&[]).to_vec();
    let sound_rom = loaded.region("soundcpu").unwrap_or(&[]).to_vec();
    let mcu_rom = loaded.region("mcu").unwrap_or(&[]).to_vec();

    let mut chars_raw = if variant == DdragonVariant::Ddragon6809 {
        let src = loaded.region("enc_chars").unwrap_or(&[]);
        let mut dst = vec![0u8; src.len()];
        for (i, slot) in dst.iter_mut().enumerate() {
            let src_idx = match i & 0x18 {
                0x00 => (i & !0x18) | 0x18,
                0x08 => i & !0x18,
                0x10 => (i & !0x18) | 0x08,
                _ => (i & !0x18) | 0x10,
            };
            if src_idx < src.len() {
                *slot = src[src_idx];
            }
        }
        dst
    } else {
        loaded.region("chars").unwrap_or(&[]).to_vec()
    };
    let mut sprites_raw = loaded.region("sprites").unwrap_or(&[]).to_vec();
    let mut tiles_raw = loaded.region("tiles").unwrap_or(&[]).to_vec();

    if encrypted_toffy {
        for b in &mut main_rom {
            *b = bitswap8(*b, 6, 7, 5, 4, 3, 2, 1, 0);
        }
        for b in &mut chars_raw {
            *b = bitswap8(*b, 7, 6, 5, 3, 4, 2, 1, 0);
        }
        for b in &mut sprites_raw {
            *b = bitswap8(*b, 7, 6, 5, 4, 3, 2, 0, 1);
        }
        let half = tiles_raw.len() / 2;
        for i in 0..half {
            tiles_raw[i] = bitswap8(tiles_raw[i], 7, 6, 1, 4, 3, 2, 5, 0);
            tiles_raw[half + i] = bitswap8(tiles_raw[half + i], 7, 6, 2, 4, 3, 5, 1, 0);
        }
    }

    let (chars_gfx, chars_count) = decode_gfx(&chars_raw, &CHAR_LAYOUT);
    let (sprites_gfx, sprites_count) = decode_tile_16x16(&sprites_raw);
    let (tiles_gfx, tiles_count) = decode_tile_16x16(&tiles_raw);

    let (adpcm0, adpcm1) = if let Some(combined) = loaded.region("adpcm_rom") {
        let half = (combined.len() / 2).min(0x8000);
        (combined[half..].to_vec(), combined[..half].to_vec())
    } else {
        (
            loaded.region("adpcm1").unwrap_or(&[]).to_vec(),
            loaded.region("adpcm2").unwrap_or(&[]).to_vec(),
        )
    };
    let oki_rom = loaded.region("oki").unwrap_or(&[]).to_vec();

    let mut adpcm = [Msm5205::new(), Msm5205::new()];
    for chip in &mut adpcm {
        chip.set_prescaler_code(2); // /48 = ~7.8125 kHz (S48_4B)
        chip.set_reset(true);
    }

    let oki = Oki6295::new(true); // PIN7_HIGH -> 1,056,000 / 132 = 8000 Hz

    let sub_variant = if variant == DdragonVariant::DdragonBla {
        M6800Variant::M6803
    } else {
        M6800Variant::Hd63701
    };
    let mut sub_m6800 = M6800Cpu::new(sub_variant);
    if variant != DdragonVariant::DdragonBla {
        // HD63701Y0 maps 256B internal RAM ($0040..=$013F) and Port 6 ($0017) externally via bus
        sub_m6800.internal_peripherals = false;
    }

    let hw = DdragonHw {
        variant,
        dip_profile,
        is_tstrike: desc.shortname == "tstrike",
        config: *config,
        main_rom,
        sub_rom,
        sound_rom,
        mcu_rom,
        adpcm_rom: [adpcm0, adpcm1],
        oki_rom,
        chars_gfx,
        chars_count,
        sprites_gfx,
        sprites_count,
        tiles_gfx,
        tiles_count,
        main_ram: vec![0; 0x1800],
        fg_ram: [0; 0x0800],
        bg_ram: [0; 0x0800],
        sprite_ram: [0; 0x0800],
        com_ram: [0; 0x0400],
        sub_ram: [0; 0x1000],
        sound_ram: [0; 0x1000],
        pal_lo: [0; 0x0200],
        pal_hi: [0; 0x0200],
        palette: [[0, 0, 0, 0xFF]; 512],
        scrollx_lo: 0,
        scrollx_hi: 0,
        scrolly_lo: 0,
        scrolly_hi: 0,
        flip_screen: false,
        technos_video_hw: if variant == DdragonVariant::Ddragon2 { 2 } else { 0 },
        main_bank: 0,
        sub_reset: false,
        sub_halt: false,
        sub_port_prev: 0,
        main_nmi: false,
        main_firq: false,
        main_irq: false,
        sub_nmi: false,
        sub_nmi_edge: false,
        sound_latch: SoundLatch::default(),
        sound_nmi_edge: false,
        mcu_port_a_out: 0xFF,
        mcu_port_b_in: 0xFF,
        main_pc_snapshot: 0,
        input: FrameInput::default(),
        vblank: false,
        ym2151: Ym2151::new(),
        ym2203: [Ym2203::new(), Ym2203::new()],
        oki,
        adpcm,
        adpcm_pos: [0; 2],
        adpcm_end: [0; 2],
        adpcm_idle: [true; 2],
        adpcm_data: [-1; 2],
    };

    let mut drv = DdragonDriver {
        desc,
        main_hd6309: Hd6309Cpu::new(),
        main_m6809: M6809Cpu::new(),
        sub_m6800,
        sub_hd6309: Hd6309Cpu::new(),
        sub_z80: crate::z80::power_on(),
        sound_m6809: M6809Cpu::new(),
        sound_z80: crate::z80::power_on(),
        darktowr_mcu: M6805Cpu::new(M6805Model::Mc68705P3),
        sub_was_reset: false,
        hw,
        fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        ym_buf: Vec::with_capacity(2048),
        pcm_buf: Vec::with_capacity(512),
        ym_accum: 0,
        pcm_accum: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl DdragonDriver {
    fn reset_sub_cpu(&mut self) {
        match self.hw.variant {
            DdragonVariant::Ddragon | DdragonVariant::Darktowr => {
                let mut bus = DdragonSub63701Bus(&mut self.hw);
                self.sub_m6800.reset(&mut bus);
            }
            DdragonVariant::DdragonBla => {
                let mut bus = DdragonSub6803Bus(&mut self.hw);
                self.sub_m6800.reset(&mut bus);
            }
            DdragonVariant::DdragonBl => {
                let mut bus = DdragonSub6309Bus(&mut self.hw);
                self.sub_hd6309.reset(&mut bus);
            }
            DdragonVariant::Ddragon2 => {
                self.sub_z80.reset();
            }
            DdragonVariant::Ddragon6809 | DdragonVariant::Toffy => {}
        }
    }

    fn step_main_cycles(&mut self, target_cycles: u32) {
        let mut ran = 0u32;
        while ran < target_cycles {
            if self.hw.variant == DdragonVariant::Ddragon6809 {
                self.main_m6809.set_nmi(self.hw.main_nmi);
                self.main_m6809.set_firq(self.hw.main_firq);
                self.main_m6809.set_irq(self.hw.main_irq);
                let mut bus = DdragonMainBus(&mut self.hw);
                ran += self.main_m6809.step(&mut bus);
            } else {
                self.hw.main_pc_snapshot = self.main_hd6309.pc;
                self.main_hd6309.set_nmi(self.hw.main_nmi);
                self.main_hd6309.set_firq(self.hw.main_firq);
                self.main_hd6309.set_irq(self.hw.main_irq);
                let mut bus = DdragonMainBus(&mut self.hw);
                ran += self.main_hd6309.step(&mut bus);
            }
        }
    }

    fn step_sub_cycles(&mut self, target_cycles: u32) {
        if self.hw.sub_reset {
            self.sub_was_reset = true;
            return;
        }
        if self.sub_was_reset {
            self.sub_was_reset = false;
            self.reset_sub_cpu();
        }
        if self.hw.sub_halt {
            return;
        }
        match self.hw.variant {
            DdragonVariant::Ddragon | DdragonVariant::Darktowr => {
                let mut ran = 0u32;
                while ran < target_cycles {
                    self.sub_m6800.set_nmi(self.hw.sub_nmi);
                    let mut bus = DdragonSub63701Bus(&mut self.hw);
                    ran += self.sub_m6800.step(&mut bus);
                }
            }
            DdragonVariant::DdragonBla => {
                let mut ran = 0u32;
                while ran < target_cycles {
                    self.sub_m6800.set_nmi(self.hw.sub_nmi);
                    let mut bus = DdragonSub6803Bus(&mut self.hw);
                    ran += self.sub_m6800.step(&mut bus);
                }
            }
            DdragonVariant::DdragonBl => {
                let mut ran = 0u32;
                while ran < target_cycles {
                    self.sub_hd6309.set_nmi(self.hw.sub_nmi);
                    let mut bus = DdragonSub6309Bus(&mut self.hw);
                    ran += self.sub_hd6309.step(&mut bus);
                }
            }
            DdragonVariant::Ddragon2 => {
                if self.hw.sub_nmi_edge {
                    self.hw.sub_nmi_edge = false;
                    self.sub_z80.nmi();
                }
                let until = self.sub_z80.cycles().saturating_add(u64::from(target_cycles));
                let mut bus = DdragonSubZ80Bus(&mut self.hw);
                self.sub_z80.run(&mut bus, until);
            }
            DdragonVariant::Ddragon6809 | DdragonVariant::Toffy => {}
        }
    }

    fn step_sound_cycles(&mut self, target_cycles: u32) {
        match self.hw.variant {
            DdragonVariant::Ddragon2 => {
                if self.hw.sound_nmi_edge {
                    self.hw.sound_nmi_edge = false;
                    self.sound_z80.nmi();
                }
                let until = self.sound_z80.cycles().saturating_add(u64::from(target_cycles));
                let mut bus = DdragonSoundZ80Bus(&mut self.hw);
                self.sound_z80.run(&mut bus, until);
            }
            DdragonVariant::Ddragon6809 => {}
            _ => {
                let mut ran = 0u32;
                while ran < target_cycles {
                    self.sound_m6809.set_irq(self.hw.sound_latch.pending);
                    self.sound_m6809.set_firq(self.hw.ym2151.irq());
                    let mut bus = DdragonSound6809Bus(&mut self.hw);
                    ran += self.sound_m6809.step(&mut bus);
                }
            }
        }
    }

    fn step_audio_slice(&mut self, render_audio: bool) {
        let total_slices = (TOTAL_SCANLINES * SLICES_PER_LINE) as u64;
        // YM2151 native rate = 3,579,545 / 64 = 55,930.39 Hz
        let ym_num = SOUND_XTAL_HZ * CYCLES_PER_FRAME_NUM;
        let ym_den = PIXEL_CLOCK_HZ * 64 * total_slices;
        self.ym_accum += ym_num;
        let ym_steps = (self.ym_accum / ym_den) as u32;
        self.ym_accum %= ym_den;
        if render_audio {
            for _ in 0..ym_steps {
                let (l, r) = self.hw.ym2151.step_sample();
                self.ym_buf.push(l);
                self.ym_buf.push(r);
            }
        } else if ym_steps > 0 {
            self.hw.ym2151.step_timers_only(ym_steps);
        }

        match self.hw.variant {
            DdragonVariant::Ddragon2 => {
                // OKI6295 native rate = 1,056,000 / 132 = 8,000 Hz
                let pcm_num = 8_000u64 * CYCLES_PER_FRAME_NUM;
                let pcm_den = PIXEL_CLOCK_HZ * total_slices;
                self.pcm_accum += pcm_num;
                let steps = (self.pcm_accum / pcm_den) as u32;
                self.pcm_accum %= pcm_den;
                for _ in 0..steps {
                    let s = self.hw.oki.step_sample(&self.hw.oki_rom);
                    if render_audio {
                        self.pcm_buf.push(s);
                    }
                }
            }
            DdragonVariant::Toffy | DdragonVariant::Ddragon6809 => {}
            _ => {
                // 2x MSM5205 @ 12MHz / 32 / 48 = 7,812.5 Hz
                let pcm_num = (MAIN_XTAL_HZ / 32) * CYCLES_PER_FRAME_NUM;
                let pcm_den = PIXEL_CLOCK_HZ * 48 * total_slices;
                self.pcm_accum += pcm_num;
                let steps = (self.pcm_accum / pcm_den) as u32;
                self.pcm_accum %= pcm_den;
                for _ in 0..steps {
                    let s0 = i32::from(self.hw.step_adpcm_vck(0));
                    let s1 = i32::from(self.hw.step_adpcm_vck(1));
                    if render_audio {
                        self.pcm_buf.push(((s0 + s1) >> 1).clamp(-32768, 32767) as i16);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for DdragonDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.hw.variant {
            DdragonVariant::Ddragon2 => {
                "HD6309E @ 3 MHz + Z80 Sub @ 4 MHz + Z80 Sound + YM2151 + OKI6295 (256x240)"
                    .to_owned()
            }
            DdragonVariant::Darktowr => {
                "HD6309E + HD63701Y0 + MC68705P3 MCU + MC6809 + YM2151 + 2x MSM5205 (256x240)"
                    .to_owned()
            }
            DdragonVariant::Toffy => "HD6309E @ 3 MHz + MC6809 + YM2151 (256x240)".to_owned(),
            _ => "HD6309E @ 3 MHz + HD63701Y0 Sub + MC6809 Sound + YM2151 + 2x MSM5205 (256x240)"
                .to_owned(),
        }
    }

    fn reset(&mut self) {
        self.hw.main_ram.fill(0);
        self.hw.fg_ram.fill(0);
        self.hw.bg_ram.fill(0);
        self.hw.sprite_ram.fill(0);
        self.hw.com_ram.fill(0);
        self.hw.sub_ram.fill(0);
        self.hw.sound_ram.fill(0);
        self.hw.pal_lo.fill(0);
        self.hw.pal_hi.fill(0);
        self.hw.palette.fill([0, 0, 0, 0xFF]);
        self.hw.scrollx_lo = 0;
        self.hw.scrollx_hi = 0;
        self.hw.scrolly_lo = 0;
        self.hw.scrolly_hi = 0;
        self.hw.flip_screen = false;
        self.hw.main_bank = 0;
        self.hw.sub_reset = false;
        self.hw.sub_halt = false;
        self.hw.sub_port_prev = 0;
        self.hw.main_nmi = false;
        self.hw.main_firq = false;
        self.hw.main_irq = false;
        self.hw.sub_nmi = false;
        self.hw.sub_nmi_edge = false;
        self.hw.sound_latch.reset();
        self.hw.sound_nmi_edge = false;
        self.hw.mcu_port_a_out = 0xFF;
        self.hw.mcu_port_b_in = 0xFF;
        self.hw.vblank = false;
        self.hw.ym2151.reset();
        self.hw.ym2203[0].reset();
        self.hw.ym2203[1].reset();
        self.hw.oki.reset();
        self.hw.oki.set_pin7(true);
        for chip in 0..2 {
            self.hw.adpcm[chip].reset();
            self.hw.adpcm[chip].set_prescaler_code(2);
            self.hw.adpcm[chip].set_reset(true);
            self.hw.adpcm_pos[chip] = 0;
            self.hw.adpcm_end[chip] = 0;
            self.hw.adpcm_idle[chip] = true;
            self.hw.adpcm_data[chip] = -1;
        }
        self.sub_was_reset = false;
        self.ym_accum = 0;
        self.pcm_accum = 0;
        self.mixer.reset();

        if self.hw.variant == DdragonVariant::Ddragon6809 {
            let mut bus = DdragonMainBus(&mut self.hw);
            self.main_m6809.reset(&mut bus);
        } else {
            let mut bus = DdragonMainBus(&mut self.hw);
            self.main_hd6309.reset(&mut bus);
        }
        self.reset_sub_cpu();
        if self.hw.variant == DdragonVariant::Ddragon2 {
            self.sound_z80.reset();
        } else {
            let mut bus = DdragonSound6809Bus(&mut self.hw);
            self.sound_m6809.reset(&mut bus);
        }
        if self.hw.variant == DdragonVariant::Darktowr {
            let mut bus = DarktowrMcuBus(&mut self.hw);
            self.darktowr_mcu.reset(&mut bus);
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.ym_buf.clear();
        self.pcm_buf.clear();

        let speed = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        // Main HD6309E @ 3 MHz -> 52,224 E-cycles/frame -> 192/line -> 48/slice
        let main_slice = ((48 * speed) / 100).max(1) as u32;
        // Sub CPU: HD63701Y0 / MC6803 / HD6309E @ 1.5 MHz -> 24/slice; DD2 Z80 @ 4 MHz -> 64/slice
        let sub_slice = if self.hw.variant == DdragonVariant::Ddragon2 { 64 } else { 24 };
        // Sound CPU: MC6809 @ 1.5 MHz -> 24/slice; DD2 Z80 @ 3.58 MHz -> 57/slice
        let sound_slice = if self.hw.variant == DdragonVariant::Ddragon2 { 57 } else { 24 };

        for scanline in 0..TOTAL_SCANLINES {
            let vcount_old =
                scanline_to_vcount(if scanline == 0 { TOTAL_SCANLINES - 1 } else { scanline - 1 });
            let vcount = scanline_to_vcount(scanline);
            self.hw.vblank = scanline >= SCREEN_H;

            if render_video && scanline > 0 && scanline <= SCREEN_H {
                self.hw.render_scanline(&mut self.fb, scanline - 1);
            }

            if vcount == 0xF8 {
                self.hw.main_nmi = true;
            }
            if (vcount_old & 8) == 0 && (vcount & 8) != 0 {
                self.hw.main_firq = true;
            }

            for _ in 0..SLICES_PER_LINE {
                self.step_main_cycles(main_slice);
                self.step_sub_cycles(sub_slice);
                self.step_sound_cycles(sound_slice);
                if self.hw.variant == DdragonVariant::Darktowr {
                    let target = self.darktowr_mcu.cycles().saturating_add(16);
                    let mut bus = DarktowrMcuBus(&mut self.hw);
                    self.darktowr_mcu.run(&mut bus, target);
                }
                self.step_audio_slice(render_audio);
            }
        }

        if render_video {
            self.hw.render_sprites_and_fg(&mut self.fb);
        }

        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
        if render_audio {
            self.mixer.mix_resampled_sum(&self.ym_buf, route(0.35, YM2151));
            if !self.pcm_buf.is_empty() {
                // Double Dragon has two MSM5205s, whose mean is in the buffer.
                let gain = if self.hw.variant == DdragonVariant::Ddragon2 {
                    route(0.20, MSM6295)
                } else {
                    route(1.0, MSM5205 * 2.0)
                };
                self.mixer.mix_resampled_mono(&self.pcm_buf, gain);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_hd6309.state(io);
        self.main_m6809.state(io);
        self.sub_m6800.state(io);
        self.sub_hd6309.state(io);
        self.sub_z80.state(io);
        self.sound_m6809.state(io);
        self.sound_z80.state(io);
        self.darktowr_mcu.state(io);
        self.sub_was_reset.state(io);

        io.bytes(&mut self.hw.main_ram);
        io.bytes(&mut self.hw.fg_ram);
        io.bytes(&mut self.hw.bg_ram);
        io.bytes(&mut self.hw.sprite_ram);
        io.bytes(&mut self.hw.com_ram);
        io.bytes(&mut self.hw.sub_ram);
        io.bytes(&mut self.hw.sound_ram);
        io.bytes(&mut self.hw.pal_lo);
        io.bytes(&mut self.hw.pal_hi);
        state_palette(&mut self.hw.palette, io);

        self.hw.scrollx_lo.state(io);
        self.hw.scrollx_hi.state(io);
        self.hw.scrolly_lo.state(io);
        self.hw.scrolly_hi.state(io);
        self.hw.flip_screen.state(io);
        self.hw.main_bank.state(io);
        self.hw.sub_reset.state(io);
        self.hw.sub_halt.state(io);
        self.hw.sub_port_prev.state(io);
        self.hw.main_nmi.state(io);
        self.hw.main_firq.state(io);
        self.hw.main_irq.state(io);
        self.hw.sub_nmi.state(io);
        self.hw.sub_nmi_edge.state(io);
        self.hw.sound_latch.state(io);
        self.hw.sound_nmi_edge.state(io);
        self.hw.mcu_port_a_out.state(io);
        self.hw.mcu_port_b_in.state(io);
        self.hw.vblank.state(io);

        self.hw.ym2151.state(io);
        self.hw.ym2203[0].state(io);
        self.hw.ym2203[1].state(io);
        self.hw.oki.state(io);
        self.hw.adpcm[0].state(io);
        self.hw.adpcm[1].state(io);
        for i in 0..2 {
            self.hw.adpcm_pos[i].state(io);
            self.hw.adpcm_end[i].state(io);
            self.hw.adpcm_idle[i].state(io);
            self.hw.adpcm_data[i].state(io);
        }
        self.ym_accum.state(io);
        self.pcm_accum.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.hw.rebuild_palette();
        }
    }
}

// ============================================================================
// China Gate / Sai Yu Gou Ma Roku (`technos_chinagat`)
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ChinagatVariant {
    /// Original China Gate / Sai Yu Gou Ma Roku (dual HD6309 + Z80 + YM2151 + OKI6295).
    Standard,
    /// Bootleg 1 (`saiyugoub1`: dual MC6809E + Z80 + YM2151 + i8748 + MSM5205).
    Bootleg1,
    /// Bootleg 2 (`saiyugoub2`: dual MC6809E + Z80 + dual YM2203).
    Bootleg2,
}

struct ChinagatHw {
    variant: ChinagatVariant,
    config: DriverConfig,

    // ROMs
    main_rom: Vec<u8>,
    sub_rom: Vec<u8>,
    sound_rom: Vec<u8>,
    oki_rom: Vec<u8>,
    mcu_rom: Vec<u8>,
    adpcm_rom: Vec<u8>,

    // Decoded GFX
    chars_gfx: Vec<u8>,
    chars_count: usize,
    sprites_gfx: Vec<u8>,
    sprites_count: usize,
    tiles_gfx: Vec<u8>,
    tiles_count: usize,

    // Shared & local RAM
    shared_ram: [u8; 0x2000],
    fg_ram: [u8; 0x0800],
    bg_ram: [u8; 0x0800],
    sprite_ram: [u8; 0x0180],
    sound_ram: [u8; 0x0800],
    pal_lo: [u8; 0x0180],
    pal_hi: [u8; 0x0180],
    palette: [[u8; 4]; 384],

    // Video registers
    scrollx_lo: u8,
    scrollx_hi: u8,
    scrolly_lo: u8,
    scrolly_hi: u8,
    flip_screen: bool,

    // Banking & IRQs
    main_bank: u8,
    sub_bank: u8,
    main_nmi: bool,
    main_firq: bool,
    main_irq: bool,
    sub_irq: bool,
    sound_latch: SoundLatch,
    sound_nmi_edge: bool,

    // Saiyugoub1 i8748 + MSM5205 ADPCM controller
    adpcm_addr: u32,
    i8748_p1: u8,
    i8748_p2: u8,
    pcm_shift: u8,
    pcm_nibble: u8,
    mcu_command: u8,
    adpcm_sound_irq: bool,

    // Sound chips
    ym2151: Ym2151,
    ym2203: [Ym2203; 2],
    oki: Oki6295,
    adpcm: Msm5205,

    input: FrameInput,
    vblank: bool,
}

impl ChinagatHw {
    fn update_palette(&mut self, idx: usize) {
        if idx < 384 {
            self.palette[idx] = technos_444_bgr(self.pal_hi[idx], self.pal_lo[idx]);
        }
    }

    fn rebuild_palette(&mut self) {
        for i in 0..384 {
            self.update_palette(i);
        }
    }

    fn read_system(&self) -> u8 {
        let mut v = 0xFEu8;
        if self.vblank {
            v |= 0x01;
        }
        if self.input.pads[0].has(ArcadePad::COIN) {
            v &= !0x02;
        }
        if self.input.pads[1].has(ArcadePad::COIN) {
            v &= !0x04;
        }
        if self.input.pads[0].has(ArcadePad::SERVICE) || self.input.service_active {
            v &= !0x08;
        }
        v
    }

    fn read_player(&self, p: usize) -> u8 {
        let pad = self.input.pads[p];
        let (up, down, left, right) = player_dirs(&self.input, p);
        let mut v = 0xFFu8;
        if right {
            v &= !0x01;
        }
        if left {
            v &= !0x02;
        }
        if up {
            v &= !0x04;
        }
        if down {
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
        if pad.has(ArcadePad::START) {
            v &= !0x80;
        }
        v
    }

    fn main_read(&mut self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.shared_ram[usize::from(addr)],
            0x2000..=0x27FF => self.fg_ram[usize::from(addr - 0x2000)],
            0x2800..=0x2FFF => self.bg_ram[usize::from(addr - 0x2800)],
            0x3800..=0x397F => self.sprite_ram[usize::from(addr - 0x3800)],
            0x3F00 => self.read_system(),
            0x3F01 => {
                if self.config.dip_a != 0 {
                    self.config.dip_a
                } else {
                    0xBF // 1C_1C, Flip off
                }
            }
            0x3F02 => {
                if self.config.dip_b != 0 {
                    self.config.dip_b
                } else {
                    0xE7 // Normal, Demo sound on, Timer 55, 2 lives
                }
            }
            0x3F03 => self.read_player(0),
            0x3F04 => self.read_player(1),
            0x4000..=0x7FFF => {
                let off = 0x10000
                    + usize::from(self.main_bank & 0x07) * 0x4000
                    + usize::from(addr - 0x4000);
                self.main_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.main_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn main_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.shared_ram[usize::from(addr)] = val,
            0x2000..=0x27FF => self.fg_ram[usize::from(addr - 0x2000)] = val,
            0x2800..=0x2FFF => self.bg_ram[usize::from(addr - 0x2800)] = val,
            0x3000..=0x317F => {
                let idx = usize::from(addr - 0x3000);
                self.pal_lo[idx] = val;
                self.update_palette(idx);
            }
            0x3400..=0x357F => {
                let idx = usize::from(addr - 0x3400);
                self.pal_hi[idx] = val;
                self.update_palette(idx);
            }
            0x3800..=0x397F => self.sprite_ram[usize::from(addr - 0x3800)] = val,
            0x3E00 => {
                self.sound_latch.write(val);
                self.sound_nmi_edge = true;
            }
            0x3E01 => self.main_nmi = false,
            0x3E02 => self.main_firq = false,
            0x3E03 => self.main_irq = false,
            0x3E04 => self.sub_irq = true,
            0x3E06 => self.scrolly_lo = val,
            0x3E07 => self.scrollx_lo = val,
            0x3F00 => {
                self.scrollx_hi = val & 0x01;
                self.scrolly_hi = (val >> 1) & 0x01;
                self.flip_screen = (val & 0x04) == 0;
            }
            0x3F01 => self.main_bank = val & 0x07,
            _ => {}
        }
    }

    fn sub_read(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x1FFF => self.shared_ram[usize::from(addr)],
            0x4000..=0x7FFF => {
                let off = 0x10000
                    + usize::from(self.sub_bank & 0x07) * 0x4000
                    + usize::from(addr - 0x4000);
                self.sub_rom.get(off).copied().unwrap_or(0xFF)
            }
            0x8000..=0xFFFF => self.sub_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    fn sub_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => self.shared_ram[usize::from(addr)] = val,
            0x2000 => self.sub_bank = val & 0x07,
            0x2800 => self.sub_irq = false,
            _ => {}
        }
    }

    fn render_scanline(&self, fb: &mut Framebuffer, scanline: usize) {
        if scanline >= SCREEN_H {
            return;
        }
        let scrollx = ((u32::from(self.scrollx_hi) << 8) | u32::from(self.scrollx_lo)) as i32;
        let scrolly = ((u32::from(self.scrolly_hi) << 8) | u32::from(self.scrolly_lo)) as i32;
        let rgba = fb.rgba_mut();
        let row_off = scanline * SCREEN_W * 4;

        let sy_base = if self.flip_screen {
            (SCREEN_H as i32 - 1 - scanline as i32) + 8 + scrolly
        } else {
            scanline as i32 + 8 + scrolly
        };
        let bg_y = (sy_base & 0x1FF) as usize;
        let bg_tile_row = bg_y >> 4;
        let bg_py = bg_y & 0x0F;

        for sx in 0..SCREEN_W {
            let bx_base = if self.flip_screen {
                (SCREEN_W as i32 - 1 - sx as i32) + scrollx
            } else {
                sx as i32 + scrollx
            };
            let bg_x = (bx_base & 0x1FF) as usize;
            let bg_tile_col = bg_x >> 4;
            let bg_px = bg_x & 0x0F;

            let tile_index = (bg_tile_col & 0x0F)
                | ((bg_tile_row & 0x0F) << 4)
                | ((bg_tile_col & 0x10) << 4)
                | ((bg_tile_row & 0x10) << 5);
            let off = (tile_index << 1) & 0x07FE;
            let attr = self.bg_ram[off];
            let lo = self.bg_ram[off | 1];
            let code = usize::from(lo) | (usize::from(attr & 0x07) << 8);
            let color = usize::from((attr >> 3) & 0x07);
            let flipx = (attr & 0x40) != 0;
            let flipy = (attr & 0x80) != 0;

            let col = if self.tiles_count > 0 {
                let px = if flipx { 15 - bg_px } else { bg_px };
                let py = if flipy { 15 - bg_py } else { bg_py };
                let pen = self.tiles_gfx[(code % self.tiles_count) * 256 + py * 16 + px];
                let pal_idx = 256 + color * 16 + usize::from(pen);
                self.palette.get(pal_idx).copied().unwrap_or([0, 0, 0, 0xFF])
            } else {
                [0, 0, 0, 0xFF]
            };
            let dst = row_off + sx * 4;
            rgba[dst..dst + 4].copy_from_slice(&col);
        }
    }

    fn render_sprites_and_fg(&self, fb: &mut Framebuffer) {
        if self.sprites_count > 0 {
            let bytes = self.sprite_ram.len();
            let mut i = 0;
            while i + 4 < bytes {
                let attr = self.sprite_ram[i + 1];
                if (attr & 0x80) != 0 {
                    let mut sx =
                        240 - i32::from(self.sprite_ram[i + 4]) + (i32::from(attr & 2) << 7);
                    let mut sy = 232 - i32::from(self.sprite_ram[i]) + (i32::from(attr & 1) << 8);
                    if sx < -7 && sx > -16 {
                        sx += 256;
                    }
                    if sy < -7 && sy > -16 {
                        sy += 256;
                    }
                    let size = ((attr & 0x30) >> 4) as usize;
                    let mut flipx = (attr & 8) != 0;
                    let mut flipy = (attr & 4) != 0;
                    let mut dx = -16i32;
                    let mut dy = -16i32;

                    let color = usize::from(self.sprite_ram[i + 2] >> 4);
                    let mut which = usize::from(self.sprite_ram[i + 3])
                        | (usize::from(self.sprite_ram[i + 2] & 0x0F) << 8);

                    if self.flip_screen {
                        sx = 240 - sx;
                        sy = 240 - 16 - sy;
                        flipx = !flipx;
                        flipy = !flipy;
                        dx = -dx;
                        dy = -dy;
                    }
                    which &= !size;
                    let color_base = 128 + (color & 0x07) * 16;

                    match size {
                        0 => blit_tile(
                            fb,
                            &self.sprites_gfx,
                            self.sprites_count,
                            16,
                            16,
                            which,
                            &self.palette,
                            color_base,
                            sx,
                            sy,
                            flipx,
                            flipy,
                            Some(0),
                        ),
                        1 => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 1,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                        2 => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 2,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                        _ => {
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 1,
                                &self.palette,
                                color_base,
                                sx + dx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 2,
                                &self.palette,
                                color_base,
                                sx,
                                sy + dy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                            blit_tile(
                                fb,
                                &self.sprites_gfx,
                                self.sprites_count,
                                16,
                                16,
                                which + 3,
                                &self.palette,
                                color_base,
                                sx,
                                sy,
                                flipx,
                                flipy,
                                Some(0),
                            );
                        }
                    }
                }
                i += 5;
            }
        }

        // Foreground 8x8 tilemap (China Gate: 4-bit color = attr >> 4, 12-bit code)
        if self.chars_count > 0 {
            let rgba = fb.rgba_mut();
            for sy in 0..SCREEN_H {
                let fy = if self.flip_screen {
                    ((SCREEN_H - 1 - sy) + 8) & 0xFF
                } else {
                    (sy + 8) & 0xFF
                };
                let tile_row = fy >> 3;
                let py = fy & 7;
                let dst_row = sy * SCREEN_W * 4;
                for sx in 0..SCREEN_W {
                    let fx = if self.flip_screen { SCREEN_W - 1 - sx } else { sx };
                    let tile_col = fx >> 3;
                    let px = fx & 7;
                    let off = ((tile_row * 32 + tile_col) << 1) & 0x07FE;
                    let attr = self.fg_ram[off];
                    let lo = self.fg_ram[off | 1];
                    let code = usize::from(lo) | (usize::from(attr & 0x0F) << 8);
                    let color = usize::from(attr >> 4);
                    let pen = self.chars_gfx[(code % self.chars_count) * 64 + py * 8 + px];
                    if pen != 0 {
                        let cidx = color * 16 + usize::from(pen);
                        let col = self.palette.get(cidx).copied().unwrap_or([0, 0, 0, 0xFF]);
                        let dst = dst_row + sx * 4;
                        rgba[dst..dst + 4].copy_from_slice(&col);
                    }
                }
            }
        }
    }
}

struct ChinagatMainBus<'a>(&'a mut ChinagatHw);
impl Hd6309Bus for ChinagatMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}
impl M6809Bus for ChinagatMainBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.main_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.main_write(addr, val);
    }
}

struct ChinagatSubBus<'a>(&'a mut ChinagatHw);
impl Hd6309Bus for ChinagatSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.sub_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.sub_write(addr, val);
    }
}
impl M6809Bus for ChinagatSubBus<'_> {
    fn read(&mut self, addr: u16) -> u8 {
        self.0.sub_read(addr)
    }
    fn write(&mut self, addr: u16, val: u8) {
        self.0.sub_write(addr, val);
    }
}

struct ChinagatSoundBus<'a>(&'a mut ChinagatHw);
impl Z80Bus for ChinagatSoundBus<'_> {
    fn read(&mut self, addr: u16, _at: u64) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.0.sound_rom.get(usize::from(addr)).copied().unwrap_or(0xFF),
            0x8000..=0x87FF => self.0.sound_ram[usize::from(addr - 0x8000)],
            0x8800..=0x8801 => {
                if self.0.variant == ChinagatVariant::Bootleg2 {
                    self.0.ym2203[0].read_port((addr & 1) as u8)
                } else {
                    self.0.ym2151.read_port((addr & 1) as u8)
                }
            }
            0x8804..=0x8805 if self.0.variant == ChinagatVariant::Bootleg2 => {
                self.0.ym2203[1].read_port((addr & 1) as u8)
            }
            0x9800 if self.0.variant == ChinagatVariant::Standard => self.0.oki.read_status(),
            0xA000 => self.0.sound_latch.read(),
            _ => 0xFF,
        }
    }
    fn write(&mut self, addr: u16, val: u8, _at: u64) {
        match addr {
            0x8000..=0x87FF => self.0.sound_ram[usize::from(addr - 0x8000)] = val,
            0x8800..=0x8801 => {
                if self.0.variant == ChinagatVariant::Bootleg2 {
                    self.0.ym2203[0].write_port((addr & 1) as u8, val);
                } else {
                    self.0.ym2151.write_port((addr & 1) as u8, val);
                }
            }
            0x8804..=0x8805 if self.0.variant == ChinagatVariant::Bootleg2 => {
                self.0.ym2203[1].write_port((addr & 1) as u8, val);
            }
            0x9800 => match self.0.variant {
                ChinagatVariant::Standard => self.0.oki.write(val, &self.0.oki_rom),
                ChinagatVariant::Bootleg1 => self.0.mcu_command = val,
                ChinagatVariant::Bootleg2 => {}
            },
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
        if self.0.variant == ChinagatVariant::Bootleg2 {
            self.0.ym2203[0].irq()
        } else {
            self.0.ym2151.irq()
        }
    }
}

struct ChinagatMcuBus<'a>(&'a mut ChinagatHw);
impl Mcs48Bus for ChinagatMcuBus<'_> {
    fn program(&mut self, addr: u16, _at: u64) -> u8 {
        self.0.mcu_rom.get(usize::from(addr) & 0x07FF).copied().unwrap_or(0xFF)
    }
    fn bus_input(&mut self, _at: u64) -> u8 {
        self.0.mcu_command
    }
    fn output(&mut self, port: u8, val: u8, _at: u64) {
        if port == 1 {
            self.0.i8748_p1 = val;
        } else if port == 2 {
            if (val & 0x80) != 0 {
                self.0.pcm_nibble = 0x0F;
                self.0.adpcm.set_reset(true);
            } else {
                self.0.adpcm.set_reset(false);
                if (self.0.i8748_p2 & 0x0C) != (val & 0x0C) {
                    if (self.0.i8748_p2 & 0x0C) == 0 {
                        self.0.adpcm_addr =
                            (self.0.adpcm_addr & 0x3807F) | (u32::from(self.0.i8748_p1) << 7);
                    }
                    if (self.0.i8748_p2 & 0x0C) == 4 {
                        self.0.adpcm_addr =
                            (self.0.adpcm_addr & 0x3FF80) | (u32::from(self.0.i8748_p1) >> 1);
                        self.0.pcm_shift = (self.0.i8748_p1 & 1) * 4;
                    }
                }
                self.0.adpcm_addr = (self.0.adpcm_addr & 0x07FFF) | (u32::from(val & 0x70) << 11);
                let idx = (self.0.adpcm_addr as usize) & 0x3FFFF;
                let raw = self.0.adpcm_rom.get(idx).copied().unwrap_or(0);
                self.0.pcm_nibble = (raw >> self.0.pcm_shift) & 0x0F;
                if (self.0.i8748_p2 & 0x0C) >= 8 && (val & 0x0C) == 4 {
                    self.0.adpcm.write_data(self.0.pcm_nibble);
                }
            }
            self.0.i8748_p2 = val;
        }
    }
    fn t1(&mut self, _at: u64) -> bool {
        if self.0.adpcm_sound_irq {
            self.0.adpcm_sound_irq = false;
            true
        } else {
            false
        }
    }
}

/// Technos China Gate / Sai Yu Gou Ma Roku board driver.
pub struct ChinagatDriver {
    desc: &'static RomSetDesc,
    main_hd6309: Hd6309Cpu,
    main_m6809: M6809Cpu,
    sub_hd6309: Hd6309Cpu,
    sub_m6809: M6809Cpu,
    sound_z80: Z80Cpu,
    mcu_8748: Mcs48Cpu,
    hw: ChinagatHw,
    fb: Framebuffer,
    mixer: AudioMixer,
    fm_buf: Vec<i16>,
    pcm_buf: Vec<i16>,
    fm_accum: u64,
    pcm_accum: u64,
}

fn remap_chinagat_rom(raw: &[u8]) -> Vec<u8> {
    let mut out = vec![0xFFu8; 0x28000];
    if raw.len() >= 0x20000 {
        out[0x10000..0x28000].copy_from_slice(&raw[0x00000..0x18000]);
        out[0x08000..0x10000].copy_from_slice(&raw[0x18000..0x20000]);
    }
    out
}

fn create_chinagat_driver(
    loaded: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    let desc = loaded.desc;
    let variant = match desc.shortname {
        "saiyugoub1" => ChinagatVariant::Bootleg1,
        "saiyugoub2" => ChinagatVariant::Bootleg2,
        _ => ChinagatVariant::Standard,
    };

    let main_rom = remap_chinagat_rom(loaded.require_region("maincpu")?);
    let sub_rom = remap_chinagat_rom(loaded.require_region("sub")?);
    let sound_rom = loaded.require_region("soundcpu")?.to_vec();
    let oki_rom = loaded.region("oki").unwrap_or(&[]).to_vec();
    let mcu_rom = loaded.region("mcu").unwrap_or(&[]).to_vec();
    let adpcm_rom = loaded.region("adpcm").unwrap_or(&[]).to_vec();

    let (chars_gfx, chars_count) = decode_gfx(loaded.require_region("chars")?, &CHAR_LAYOUT);
    let (sprites_gfx, sprites_count) = decode_tile_16x16(loaded.require_region("sprites")?);
    let (tiles_gfx, tiles_count) = decode_tile_16x16(loaded.require_region("tiles")?);

    let oki = Oki6295::new(true);
    let mut adpcm = Msm5205::new();
    adpcm.set_prescaler_code(1); // S64_4B
    adpcm.set_reset(true);

    let hw = ChinagatHw {
        variant,
        config: *config,
        main_rom,
        sub_rom,
        sound_rom,
        oki_rom,
        mcu_rom,
        adpcm_rom,
        chars_gfx,
        chars_count,
        sprites_gfx,
        sprites_count,
        tiles_gfx,
        tiles_count,
        shared_ram: [0; 0x2000],
        fg_ram: [0; 0x0800],
        bg_ram: [0; 0x0800],
        sprite_ram: [0; 0x0180],
        sound_ram: [0; 0x0800],
        pal_lo: [0; 0x0180],
        pal_hi: [0; 0x0180],
        palette: [[0, 0, 0, 0xFF]; 384],
        scrollx_lo: 0,
        scrollx_hi: 0,
        scrolly_lo: 0,
        scrolly_hi: 0,
        flip_screen: false,
        main_bank: 0,
        sub_bank: 0,
        main_nmi: false,
        main_firq: false,
        main_irq: false,
        sub_irq: false,
        sound_latch: SoundLatch::default(),
        sound_nmi_edge: false,
        adpcm_addr: 0,
        i8748_p1: 0,
        i8748_p2: 0,
        pcm_shift: 0,
        pcm_nibble: 0,
        mcu_command: 0,
        adpcm_sound_irq: false,
        ym2151: Ym2151::new(),
        ym2203: [Ym2203::new(), Ym2203::new()],
        oki,
        adpcm,
        input: FrameInput::default(),
        vblank: false,
    };

    let mut drv = ChinagatDriver {
        desc,
        main_hd6309: Hd6309Cpu::new(),
        main_m6809: M6809Cpu::new(),
        sub_hd6309: Hd6309Cpu::new(),
        sub_m6809: M6809Cpu::new(),
        sound_z80: crate::z80::power_on(),
        mcu_8748: Mcs48Cpu::new(Mcs48Model::I8048),
        hw,
        fb: Framebuffer::new(SCREEN_W as u32, SCREEN_H as u32),
        mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
        fm_buf: Vec::with_capacity(2048),
        pcm_buf: Vec::with_capacity(512),
        fm_accum: 0,
        pcm_accum: 0,
    };
    drv.reset();
    Ok(Box::new(drv))
}

impl ArcadeDriver for ChinagatDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        format!(
            "Dual HD6309 @ 1.5 MHz + Z80 Sound + YM2151 + OKI6295 (256x240 @ {:.2} Hz)",
            FRAME_RATE_HZ
        )
    }

    fn reset(&mut self) {
        self.hw.shared_ram.fill(0);
        self.hw.fg_ram.fill(0);
        self.hw.bg_ram.fill(0);
        self.hw.sprite_ram.fill(0);
        self.hw.sound_ram.fill(0);
        self.hw.pal_lo.fill(0);
        self.hw.pal_hi.fill(0);
        self.hw.palette.fill([0, 0, 0, 0xFF]);
        self.hw.scrollx_lo = 0;
        self.hw.scrollx_hi = 0;
        self.hw.scrolly_lo = 0;
        self.hw.scrolly_hi = 0;
        self.hw.flip_screen = false;
        self.hw.main_bank = 0;
        self.hw.sub_bank = 0;
        self.hw.main_nmi = false;
        self.hw.main_firq = false;
        self.hw.main_irq = false;
        self.hw.sub_irq = false;
        self.hw.sound_latch.reset();
        self.hw.sound_nmi_edge = false;
        self.hw.adpcm_addr = 0;
        self.hw.i8748_p1 = 0;
        self.hw.i8748_p2 = 0;
        self.hw.pcm_shift = 0;
        self.hw.pcm_nibble = 0;
        self.hw.mcu_command = 0;
        self.hw.adpcm_sound_irq = false;
        self.hw.ym2151.reset();
        self.hw.ym2203[0].reset();
        self.hw.ym2203[1].reset();
        self.hw.oki.reset();
        self.hw.oki.set_pin7(true);
        self.hw.adpcm.reset();
        self.hw.adpcm.set_prescaler_code(1);
        self.hw.adpcm.set_reset(true);
        self.fm_accum = 0;
        self.pcm_accum = 0;
        self.mixer.reset();

        if self.hw.variant == ChinagatVariant::Standard {
            {
                let mut bus = ChinagatMainBus(&mut self.hw);
                self.main_hd6309.reset(&mut bus);
            }
            {
                let mut bus = ChinagatSubBus(&mut self.hw);
                self.sub_hd6309.reset(&mut bus);
            }
        } else {
            {
                let mut bus = ChinagatMainBus(&mut self.hw);
                self.main_m6809.reset(&mut bus);
            }
            {
                let mut bus = ChinagatSubBus(&mut self.hw);
                self.sub_m6809.reset(&mut bus);
            }
        }
        self.sound_z80.reset();
        self.mcu_8748.reset();
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.hw.input = *input;
        self.fm_buf.clear();
        self.pcm_buf.clear();

        let speed = u64::from(self.hw.config.cpu_speed_percent.clamp(25, 400));
        // 1.5 MHz main & sub -> 26,112 E-cycles/frame -> 96/line -> 24/slice
        let cpu_slice = ((24 * speed) / 100).max(1) as u32;
        // Sound Z80 @ 3.579545 MHz -> 57/slice
        let sound_slice = 57u32;
        let total_slices = (TOTAL_SCANLINES * SLICES_PER_LINE) as u64;

        for scanline in 0..TOTAL_SCANLINES {
            let vcount_old =
                scanline_to_vcount(if scanline == 0 { TOTAL_SCANLINES - 1 } else { scanline - 1 });
            let vcount = scanline_to_vcount(scanline);
            self.hw.vblank = scanline >= SCREEN_H;

            if render_video && scanline > 0 && scanline <= SCREEN_H {
                self.hw.render_scanline(&mut self.fb, scanline - 1);
            }

            if vcount == 0xF8 {
                self.hw.main_nmi = true;
            }
            if (vcount_old & 8) == 0 && (vcount & 8) != 0 {
                self.hw.main_firq = true;
            }

            for _ in 0..SLICES_PER_LINE {
                if self.hw.variant == ChinagatVariant::Standard {
                    let mut ran = 0u32;
                    while ran < cpu_slice {
                        self.main_hd6309.set_nmi(self.hw.main_nmi);
                        self.main_hd6309.set_firq(self.hw.main_firq);
                        self.main_hd6309.set_irq(self.hw.main_irq);
                        let mut bus = ChinagatMainBus(&mut self.hw);
                        ran += self.main_hd6309.step(&mut bus);
                    }
                    let mut sran = 0u32;
                    while sran < cpu_slice {
                        self.sub_hd6309.set_irq(self.hw.sub_irq);
                        let mut bus = ChinagatSubBus(&mut self.hw);
                        sran += self.sub_hd6309.step(&mut bus);
                    }
                } else {
                    let mut ran = 0u32;
                    while ran < cpu_slice {
                        self.main_m6809.set_nmi(self.hw.main_nmi);
                        self.main_m6809.set_firq(self.hw.main_firq);
                        self.main_m6809.set_irq(self.hw.main_irq);
                        let mut bus = ChinagatMainBus(&mut self.hw);
                        ran += self.main_m6809.step(&mut bus);
                    }
                    let mut sran = 0u32;
                    while sran < cpu_slice {
                        self.sub_m6809.set_irq(self.hw.sub_irq);
                        let mut bus = ChinagatSubBus(&mut self.hw);
                        sran += self.sub_m6809.step(&mut bus);
                    }
                }

                if self.hw.sound_nmi_edge {
                    self.hw.sound_nmi_edge = false;
                    self.sound_z80.nmi();
                }
                let until = self.sound_z80.cycles().saturating_add(u64::from(sound_slice));
                let mut bus = ChinagatSoundBus(&mut self.hw);
                self.sound_z80.run(&mut bus, until);

                if self.hw.variant == ChinagatVariant::Bootleg1 {
                    let target = self.mcu_8748.cycles().saturating_add(10);
                    let mut bus = ChinagatMcuBus(&mut self.hw);
                    self.mcu_8748.run(&mut bus, target);
                }

                // FM audio stepping
                if self.hw.variant == ChinagatVariant::Bootleg2 {
                    let div = u64::from(self.hw.ym2203[0].clocks_per_sample()).max(1);
                    self.fm_accum += SOUND_XTAL_HZ * CYCLES_PER_FRAME_NUM;
                    let den = PIXEL_CLOCK_HZ * div * total_slices;
                    let steps = (self.fm_accum / den) as u32;
                    self.fm_accum %= den;
                    if render_audio {
                        for _ in 0..steps {
                            let (fm, ssg) = (route(0.80, YM2203_FM), route(0.50, YM2203_SSG));
                            let m = half(
                                self.hw.ym2203[0].step_sample_mixed(fm, ssg)
                                    + self.hw.ym2203[1].step_sample_mixed(fm, ssg),
                            );
                            self.fm_buf.push(m);
                            self.fm_buf.push(m);
                        }
                    } else if steps > 0 {
                        self.hw.ym2203[0].step_timers_only(steps);
                        self.hw.ym2203[1].step_timers_only(steps);
                    }
                } else {
                    let ym_den = PIXEL_CLOCK_HZ * 64 * total_slices;
                    self.fm_accum += SOUND_XTAL_HZ * CYCLES_PER_FRAME_NUM;
                    let steps = (self.fm_accum / ym_den) as u32;
                    self.fm_accum %= ym_den;
                    if render_audio {
                        for _ in 0..steps {
                            let (l, r) = self.hw.ym2151.step_sample();
                            self.fm_buf.push(l);
                            self.fm_buf.push(r);
                        }
                    } else if steps > 0 {
                        self.hw.ym2151.step_timers_only(steps);
                    }
                }

                // PCM stepping
                match self.hw.variant {
                    ChinagatVariant::Standard => {
                        let oki_rate = 1_065_000u64 / 132;
                        self.pcm_accum += oki_rate * CYCLES_PER_FRAME_NUM;
                        let den = PIXEL_CLOCK_HZ * total_slices;
                        let steps = (self.pcm_accum / den) as u32;
                        self.pcm_accum %= den;
                        for _ in 0..steps {
                            let s = self.hw.oki.step_sample(&self.hw.oki_rom);
                            if render_audio {
                                self.pcm_buf.push(s);
                            }
                        }
                    }
                    ChinagatVariant::Bootleg1 => {
                        self.pcm_accum += 6_030u64 * CYCLES_PER_FRAME_NUM;
                        let den = PIXEL_CLOCK_HZ * total_slices;
                        let steps = (self.pcm_accum / den) as u32;
                        self.pcm_accum %= den;
                        for _ in 0..steps {
                            self.hw.adpcm_sound_irq = true;
                            let s = self.hw.adpcm.step_vck();
                            if render_audio {
                                self.pcm_buf.push(s);
                            }
                        }
                    }
                    ChinagatVariant::Bootleg2 => {}
                }
            }
        }

        if render_video {
            self.hw.render_sprites_and_fg(&mut self.fb);
        }

        self.mixer.begin_frame(AUDIO_FRAMES_PER_VIDEO_FRAME);
        if render_audio {
            if self.hw.variant == ChinagatVariant::Bootleg2 {
                self.mixer.mix_resampled_stereo(&self.fm_buf, DOUBLE);
            } else {
                self.mixer.mix_resampled_sum(&self.fm_buf, route(0.80, YM2151));
            }
            if !self.pcm_buf.is_empty() {
                let gain = if self.hw.variant == ChinagatVariant::Bootleg1 {
                    route(0.60, MSM5205)
                } else {
                    route(0.80, MSM6295)
                };
                self.mixer.mix_resampled_mono(&self.pcm_buf, gain);
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: self.fb.width(), height: self.fb.height(), rgba: self.fb.rgba() }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.hw.config = *config;
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.shared_ram)
    }

    fn state(&mut self, io: &mut StateIo) {
        self.main_hd6309.state(io);
        self.main_m6809.state(io);
        self.sub_hd6309.state(io);
        self.sub_m6809.state(io);
        self.sound_z80.state(io);
        self.mcu_8748.state(io);

        io.bytes(&mut self.hw.shared_ram);
        io.bytes(&mut self.hw.fg_ram);
        io.bytes(&mut self.hw.bg_ram);
        io.bytes(&mut self.hw.sprite_ram);
        io.bytes(&mut self.hw.sound_ram);
        io.bytes(&mut self.hw.pal_lo);
        io.bytes(&mut self.hw.pal_hi);
        state_palette(&mut self.hw.palette, io);

        self.hw.scrollx_lo.state(io);
        self.hw.scrollx_hi.state(io);
        self.hw.scrolly_lo.state(io);
        self.hw.scrolly_hi.state(io);
        self.hw.flip_screen.state(io);
        self.hw.main_bank.state(io);
        self.hw.sub_bank.state(io);
        self.hw.main_nmi.state(io);
        self.hw.main_firq.state(io);
        self.hw.main_irq.state(io);
        self.hw.sub_irq.state(io);
        self.hw.sound_latch.state(io);
        self.hw.sound_nmi_edge.state(io);
        self.hw.adpcm_addr.state(io);
        self.hw.i8748_p1.state(io);
        self.hw.i8748_p2.state(io);
        self.hw.pcm_shift.state(io);
        self.hw.pcm_nibble.state(io);
        self.hw.mcu_command.state(io);
        self.hw.adpcm_sound_irq.state(io);
        self.hw.vblank.state(io);

        self.hw.ym2151.state(io);
        self.hw.ym2203[0].state(io);
        self.hw.ym2203[1].state(io);
        self.hw.oki.state(io);
        self.hw.adpcm.state(io);
        self.fm_accum.state(io);
        self.pcm_accum.state(io);
        self.mixer.state(io);
        if io.loading() {
            self.hw.rebuild_palette();
        }
    }
}
