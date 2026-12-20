//! Psikyo SH201B / KA302C / SH403 / SH404 arcade driver.
//!
//! Hardware summary (audited against MAME `mame0289` `src/mame/psikyo/psikyo.cpp`,
//! `psikyo.h`, `psikyo_v.cpp`, and `3rdparty/ymfm/src/ymfm_pcm.cpp`):
//! - Main CPU: Motorola MC68EC020 @ 16 MHz (`tengaibl` @ 14.318181 MHz).
//! - Sound subsystem (board dependent):
//!   - SH201B (`samuraia`, `sngkace`): Z80 @ 4 MHz + YM2610 @ 8 MHz.
//!   - KA302C / SH403 (`gunbird`, `btlkroad`, `s1945n`): LZ8420M (Z80) @ 8 MHz + YM2610 @ 8 MHz.
//!   - SH404 (`s1945`, `tengai`): LZ8420M (Z80) @ 8 MHz + YMF278B (OPL4: OPL3 FM + 24-ch PCM) @ 33.8688 MHz
//!     + SH404 MCU protection interface.
//!   - Bootlegs (`s1945bl`, `tengaibl`): 1x or 2x banked OKI MSM6295 @ 1 MHz directly on 68EC020.
//! - Video: 320x224 @ 59.923 Hz (59.3 Hz bootlegs), 4096-color `xRGB_555` palette,
//!   2 dynamic-size 16x16x4 scrolling tilemaps with per-line/per-tile rowscroll,
//!   and 2-frame buffered zoomed multi-tile 16x16x4 sprites with ROM LUT.

use cab_board::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame};
use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, YM2610_ADPCM_A, YM2610_SSG, YMF278B_PCM, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_m68020::{Bus as M68020Bus, Cpu as M68020Cpu, Model as M68020Model};
use forge_oki6295::Oki6295;
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2610::Ym2610;
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::psikyo_manifests::ROM_SETS;
use super::shared::{
    pal5_to_8, read_be16, read_be32, read_u8_from_u32, read_u16_from_u32, write_be16, write_be32,
    write_u8_to_u32, write_u16_to_u32,
};

const SCREEN_W: usize = 320;
const SCREEN_H: usize = 224;
const TOTAL_LINES: usize = 262;
const VBLANK_START_LINE: usize = 224;

const MAIN_CLOCK_16MHZ: u64 = 16_000_000;
const MAIN_CLOCK_TENGAIBL: u64 = 14_318_181;
const Z80_CLOCK_4MHZ: u64 = 4_000_000;
const Z80_CLOCK_8MHZ: u64 = 8_000_000;
const YM2610_SAMPLE_RATE: f64 = 8_000_000.0 / 144.0;
const YMF278B_PCM_RATE: f64 = 33_868_800.0 / 768.0;
const OKI_CLOCK_HZ: f64 = 1_000_000.0;

/// Returns all 19 audited `mame0289` `psikyo` ROM set manifests.
#[must_use]
pub const fn rom_sets() -> &'static [RomSetDesc] {
    ROM_SETS
}

// ---------------------------------------------------------------------------
// SH404 MCU protection lookup tables (audited from mame0289 psikyo.cpp)
// ---------------------------------------------------------------------------

const S1945_TABLE: [u8; 44] = [
    0x00, 0x00, 0x64, 0xae, 0x00, 0x00, 0x26, 0x2c, 0x00, 0x00, 0x2c, 0xda, 0x00, 0x00, 0x2c, 0xbc,
    0x00, 0x00, 0x2c, 0x9e, 0x00, 0x00, 0x2f, 0x0e, 0x00, 0x00, 0x31, 0x10, 0x00, 0x00, 0xc5, 0x1e,
    0x00, 0x00, 0x32, 0x90, 0x00, 0x00, 0xac, 0x5c, 0x00, 0x00, 0x2b, 0xc0,
];

const S1945A_TABLE: [u8; 44] = [
    0x00, 0x00, 0x64, 0xbe, 0x00, 0x00, 0x26, 0x2c, 0x00, 0x00, 0x2c, 0xda, 0x00, 0x00, 0x2c, 0xbc,
    0x00, 0x00, 0x2c, 0x9e, 0x00, 0x00, 0x2f, 0x0e, 0x00, 0x00, 0x31, 0x10, 0x00, 0x00, 0xc7, 0x2a,
    0x00, 0x00, 0x32, 0x90, 0x00, 0x00, 0xad, 0x4c, 0x00, 0x00, 0x2b, 0xc0,
];

const S1945J_TABLE: [u8; 44] = [
    0x00, 0x00, 0x64, 0xb6, 0x00, 0x00, 0x26, 0x2c, 0x00, 0x00, 0x2c, 0xda, 0x00, 0x00, 0x2c, 0xbc,
    0x00, 0x00, 0x2c, 0x9e, 0x00, 0x00, 0x2f, 0x0e, 0x00, 0x00, 0x31, 0x10, 0x00, 0x00, 0xc5, 0x92,
    0x00, 0x00, 0x32, 0x90, 0x00, 0x00, 0xac, 0x64, 0x00, 0x00, 0x2b, 0xc0,
];

// ---------------------------------------------------------------------------
// Hardware variant configuration
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq)]
enum BoardKind {
    Sngkace,
    Gunbird,
    Btlkroad,
    S1945n,
    S1945Sh404,
    S1945Bl,
    TengaiBl,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum McuTableKind {
    None,
    S1945,
    S1945a,
    S1945j,
}

impl McuTableKind {
    fn lookup(self, index: u8) -> u8 {
        let idx = usize::from(index);
        match self {
            Self::None => 0,
            Self::S1945 => S1945_TABLE.get(idx).copied().unwrap_or(0),
            Self::S1945a => S1945A_TABLE.get(idx).copied().unwrap_or(0),
            Self::S1945j => S1945J_TABLE.get(idx).copied().unwrap_or(0),
        }
    }
}

#[derive(Clone, Copy)]
struct PsikyoConfig {
    board: BoardKind,
    mcu_table: McuTableKind,
    main_clock: u64,
    z80_clock: u64,
    ka302c_banking: bool,
    vblank_irq: u8,
    vblank_active_high: bool,
    region_dsw_low: u32,
    has_6_buttons: bool,
    palette_base: u32,
    soundlatch_addr: u32,
}

fn config_for_shortname(name: &str) -> PsikyoConfig {
    match name {
        "samuraia" | "samuraiak" | "sngkace" | "sngkacea" => PsikyoConfig {
            board: BoardKind::Sngkace,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_4MHZ,
            ka302c_banking: false,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0013,
        },
        "gunbird" | "gunbirdk" | "gunbirdj" => PsikyoConfig {
            board: BoardKind::Gunbird,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: true,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0013,
        },
        "btlkroad" => PsikyoConfig {
            board: BoardKind::Btlkroad,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: true,
            vblank_irq: 4,
            vblank_active_high: true,
            region_dsw_low: 0x0000_FF70,
            has_6_buttons: true,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0013,
        },
        "btlkroadk" => PsikyoConfig {
            board: BoardKind::Btlkroad,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: true,
            vblank_irq: 4,
            vblank_active_high: true,
            region_dsw_low: 0x0000_FF7C,
            has_6_buttons: true,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0013,
        },
        "s1945n" | "s1945nj" => PsikyoConfig {
            board: BoardKind::S1945n,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: true,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0011,
        },
        "s1945" | "s1945k" => PsikyoConfig {
            board: BoardKind::S1945Sh404,
            mcu_table: McuTableKind::S1945,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: false,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0011,
        },
        "s1945a" => PsikyoConfig {
            board: BoardKind::S1945Sh404,
            mcu_table: McuTableKind::S1945a,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: false,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0011,
        },
        "s1945j" => PsikyoConfig {
            board: BoardKind::S1945Sh404,
            mcu_table: McuTableKind::S1945j,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: false,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0011,
        },
        "tengai" | "tengaij" => PsikyoConfig {
            board: BoardKind::S1945Sh404,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: false,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0011,
        },
        "s1945bl" => PsikyoConfig {
            board: BoardKind::S1945Bl,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: 0,
            ka302c_banking: true,
            vblank_irq: 1,
            vblank_active_high: true,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0,
        },
        "tengaibl" => PsikyoConfig {
            board: BoardKind::TengaiBl,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_TENGAIBL,
            z80_clock: 0,
            ka302c_banking: true,
            vblank_irq: 1,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_4000,
            soundlatch_addr: 0,
        },
        _ => PsikyoConfig {
            board: BoardKind::Gunbird,
            mcu_table: McuTableKind::None,
            main_clock: MAIN_CLOCK_16MHZ,
            z80_clock: Z80_CLOCK_8MHZ,
            ka302c_banking: true,
            vblank_irq: 4,
            vblank_active_high: false,
            region_dsw_low: 0x0000_FFFF,
            has_6_buttons: false,
            palette_base: 0x60_0000,
            soundlatch_addr: 0xC0_0013,
        },
    }
}

// ---------------------------------------------------------------------------
// Yamaha YMF278B (OPL4): forge-opl OPL3 FM + 24-ch wavetable PCM synthesizer
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct Opl4Voice {
    base_addr: u32,
    loop_pos: u32,
    end_pos: u32,
    cur_pos: u32,
    step: u32,
    format: u8,
    eg_state: u8, // 0 = off, 1 = attack, 2 = decay, 3 = sustain, 4 = release
    env_att: u16, // 0..=1023
    key_on: bool,
}

impl Default for Opl4Voice {
    fn default() -> Self {
        Self {
            base_addr: 0,
            loop_pos: 0,
            end_pos: 0,
            cur_pos: 0,
            step: 0,
            format: 0,
            eg_state: 0,
            env_att: 0x3FF,
            key_on: false,
        }
    }
}

struct Ymf278b {
    fm: Opl,
    address: u16,
    new2_flag: bool,
    next_status_id: bool,
    pcm_regs: [u8; 256],
    voices: [Opl4Voice; 24],
    env_counter: u32,
    fm_accum: f64,
    fm_last: (i16, i16),
}

const YMF278B_MIX_SCALE: [i32; 8] = [0x7FA, 0x5A4, 0x3FD, 0x2D2, 0x1FE, 0x169, 0x0FF, 0];

impl Ymf278b {
    fn new() -> Self {
        let mut s = Self {
            fm: Opl::ymf262(),
            address: 0,
            new2_flag: false,
            next_status_id: true,
            pcm_regs: [0; 256],
            voices: [Opl4Voice::default(); 24],
            env_counter: 0,
            fm_accum: 0.0,
            fm_last: (0, 0),
        };
        s.pcm_regs[0xF8] = 0x1B;
        s
    }

    fn reset(&mut self) {
        self.fm.reset();
        self.address = 0;
        self.new2_flag = false;
        self.next_status_id = true;
        self.pcm_regs.fill(0);
        self.pcm_regs[0xF8] = 0x1B;
        self.voices = [Opl4Voice::default(); 24];
        self.env_counter = 0;
        self.fm_accum = 0.0;
        self.fm_last = (0, 0);
    }

    #[inline]
    fn irq(&self) -> bool {
        self.fm.irq()
    }

    fn read(&mut self, offset: u8, pcm_rom: &[u8]) -> u8 {
        match offset & 7 {
            0 => {
                if self.next_status_id {
                    self.next_status_id = false;
                    if self.new2_flag { 0x02 } else { 0x00 }
                } else {
                    self.fm.read_status()
                }
            }
            5 => {
                if (self.address & 0x200) != 0 {
                    let reg = (self.address & 0xFF) as usize;
                    if reg == 0x06 && (self.pcm_regs[0x02] & 1) != 0 {
                        let addr = self.autoinc_mem_addr();
                        if pcm_rom.is_empty() {
                            0
                        } else {
                            pcm_rom[(addr as usize) % pcm_rom.len()]
                        }
                    } else if reg == 0x02 {
                        self.pcm_regs[0x02] | 0x20
                    } else {
                        self.pcm_regs[reg]
                    }
                } else {
                    0
                }
            }
            _ => 0xFF,
        }
    }

    fn write(&mut self, offset: u8, data: u8, pcm_rom: &[u8]) {
        match offset & 7 {
            0 => {
                self.address = u16::from(data);
                self.fm.write_port(0, data);
            }
            1 => {
                if (self.address & 0x200) == 0 {
                    self.write_fm_data(data);
                }
            }
            2 => {
                self.address = 0x100 | u16::from(data);
                self.fm.write_port(2, data);
            }
            3 => {
                if (self.address & 0x200) == 0 {
                    self.write_fm_data(data);
                }
            }
            4 => {
                self.address = 0x200 | u16::from(data);
            }
            5 => {
                if !self.new2_flag || (self.address & 0x200) == 0 {
                    return;
                }
                let reg = (self.address & 0xFF) as usize;
                if reg == 0x06 && (self.pcm_regs[0x02] & 1) != 0 {
                    let _ = self.autoinc_mem_addr();
                    return;
                }
                self.pcm_regs[reg] = data;
                if (0x08..=0x1F).contains(&reg) {
                    self.load_wavetable(reg - 0x08, pcm_rom);
                } else if (0x68..=0x7F).contains(&reg) {
                    let ch = reg - 0x68;
                    let on = (data & 0x80) != 0;
                    self.key_on_off(ch, on);
                }
            }
            _ => {}
        }
    }

    fn write_fm_data(&mut self, data: u8) {
        if self.address == 0x105 {
            let old = self.new2_flag;
            self.new2_flag = (data & 0x02) != 0;
            if !old && self.new2_flag {
                self.next_status_id = true;
            }
            self.fm.write_reg(1, 0x05, data & 0x01);
        } else if (self.address & 0x100) != 0 {
            self.fm.write_reg(1, (self.address & 0xFF) as u8, data);
        } else {
            self.fm.write_reg(0, (self.address & 0xFF) as u8, data);
        }
    }

    fn autoinc_mem_addr(&mut self) -> u32 {
        let addr = (u32::from(self.pcm_regs[0x03] & 0x3F) << 16)
            | (u32::from(self.pcm_regs[0x04]) << 8)
            | u32::from(self.pcm_regs[0x05]);
        let next = (addr + 1) & 0x3F_FFFF;
        self.pcm_regs[0x03] = ((next >> 16) & 0x3F) as u8;
        self.pcm_regs[0x04] = ((next >> 8) & 0xFF) as u8;
        self.pcm_regs[0x05] = (next & 0xFF) as u8;
        addr
    }

    #[inline]
    fn read_pcm_byte(pcm_rom: &[u8], addr: u32) -> u8 {
        if pcm_rom.is_empty() { 0 } else { pcm_rom[(addr as usize) & (pcm_rom.len() - 1)] }
    }

    fn load_wavetable(&mut self, ch: usize, pcm_rom: &[u8]) {
        let wavnum =
            u32::from(self.pcm_regs[0x08 + ch]) | (u32::from(self.pcm_regs[0x20 + ch] & 1) << 8);
        let mut header = wavnum * 12;
        if wavnum >= 384 {
            let bank = u32::from((self.pcm_regs[0x02] >> 2) & 7);
            if bank != 0 {
                header = 512 * 1024 * bank + (wavnum - 384) * 12;
            }
        }
        let b0 = Self::read_pcm_byte(pcm_rom, header);
        let format = (b0 >> 6) & 3;
        let base_addr = (u32::from(b0 & 0x3F) << 16)
            | (u32::from(Self::read_pcm_byte(pcm_rom, header + 1)) << 8)
            | u32::from(Self::read_pcm_byte(pcm_rom, header + 2));
        let loop_hi = u32::from(Self::read_pcm_byte(pcm_rom, header + 3));
        let loop_lo = u32::from(Self::read_pcm_byte(pcm_rom, header + 4));
        let loop_pos = ((loop_hi << 8) | loop_lo) << 16;

        let end_hi = u32::from(Self::read_pcm_byte(pcm_rom, header + 5));
        let end_lo = u32::from(Self::read_pcm_byte(pcm_rom, header + 6));
        let end_raw = ((end_hi << 8) | end_lo) as u16;
        let end_samples = u32::from(0u16.wrapping_sub(end_raw));
        let end_pos = end_samples << 16;

        self.pcm_regs[0x80 + ch] = Self::read_pcm_byte(pcm_rom, header + 7);
        self.pcm_regs[0x98 + ch] = Self::read_pcm_byte(pcm_rom, header + 8);
        self.pcm_regs[0xB0 + ch] = Self::read_pcm_byte(pcm_rom, header + 9);
        self.pcm_regs[0xC8 + ch] = Self::read_pcm_byte(pcm_rom, header + 10);
        self.pcm_regs[0xE0 + ch] = Self::read_pcm_byte(pcm_rom, header + 11);

        let v = &mut self.voices[ch];
        v.format = format;
        v.base_addr = base_addr;
        v.loop_pos = loop_pos;
        v.end_pos = if end_pos == 0 { 1 << 16 } else { end_pos };
        v.env_att = 0x3FF;
    }

    fn key_on_off(&mut self, ch: usize, on: bool) {
        let v = &mut self.voices[ch];
        if on && !v.key_on {
            v.key_on = true;
            v.cur_pos = 0;
            v.eg_state = 1;
            let ar = (self.pcm_regs[0x98 + ch] >> 4) & 0x0F;
            if ar >= 15 {
                v.env_att = 0;
                v.eg_state = 2;
            }
        } else if !on && v.key_on {
            v.key_on = false;
            if v.eg_state != 0 {
                v.eg_state = 4;
            }
        }
    }

    #[inline]
    fn calc_step(&self, ch: usize) -> u32 {
        let oct_raw = ((self.pcm_regs[0x38 + ch] >> 4) & 0x0F) as i8;
        let octave = i32::from((oct_raw << 4) >> 4);
        let fnum = u32::from(self.pcm_regs[0x20 + ch] >> 1)
            | (u32::from(self.pcm_regs[0x38 + ch] & 7) << 7);
        let shift = octave + 7;
        let base = 0x400 | fnum;
        if shift >= 2 {
            base.wrapping_shl((shift - 2) as u32)
        } else {
            base >> ((2 - shift) as u32)
        }
    }

    #[inline]
    fn fetch_voice_sample(v: &Opl4Voice, pcm_rom: &[u8]) -> i16 {
        if pcm_rom.is_empty() {
            return 0;
        }
        let mask = pcm_rom.len() - 1;
        let pos = v.cur_pos >> 16;
        let addr = v.base_addr;
        match v.format {
            0 => (pcm_rom[(addr.wrapping_add(pos) as usize) & mask] as i8 as i16) << 8,
            2 => {
                let a = addr.wrapping_add(pos * 2) as usize;
                let hi = i16::from(pcm_rom[a & mask]);
                let lo = i16::from(pcm_rom[(a + 1) & mask]);
                (hi << 8) | lo
            }
            _ => {
                let a = addr.wrapping_add((pos / 2) * 3) as usize;
                if (pos & 1) == 0 {
                    let b0 = i16::from(pcm_rom[a & mask]);
                    let b1 = i16::from(pcm_rom[(a + 1) & mask]);
                    (b0 << 8) | ((b1 << 4) & 0xF0)
                } else {
                    let b1 = i16::from(pcm_rom[(a + 1) & mask]);
                    let b2 = i16::from(pcm_rom[(a + 2) & mask]);
                    (b2 << 8) | (b1 & 0xF0)
                }
            }
        }
    }

    fn step_sample(&mut self, pcm_rom: &[u8]) -> (i16, i16) {
        // Step OPL3 FM at 49,715.9 Hz relative to 44,100 Hz PCM clock.
        self.fm_accum += 49_715.90277777778 / YMF278B_PCM_RATE;
        while self.fm_accum >= 1.0 {
            self.fm_accum -= 1.0;
            self.fm_last = self.fm.step_sample_stereo();
        }

        self.env_counter = self.env_counter.wrapping_add(1);
        let mut pcm_l: i32 = 0;
        let mut pcm_r: i32 = 0;

        for ch in 0..24 {
            let step = self.calc_step(ch);
            let reg_tl = u16::from((self.pcm_regs[0x50 + ch] >> 1) & 0x7F);
            let reg_pan = (self.pcm_regs[0x68 + ch] & 0x0F) as i8;
            let pan = (reg_pan << 4) >> 4;
            let damp = (self.pcm_regs[0x68 + ch] & 0x40) != 0;
            let ar = (self.pcm_regs[0x98 + ch] >> 4) & 0x0F;
            let dr = self.pcm_regs[0x98 + ch] & 0x0F;
            let sl = u16::from((self.pcm_regs[0xB0 + ch] >> 4) & 0x0F);
            let sr = self.pcm_regs[0xB0 + ch] & 0x0F;
            let rr = self.pcm_regs[0xC8 + ch] & 0x0F;

            let v = &mut self.voices[ch];
            v.step = step;
            if v.eg_state == 0 {
                continue;
            }

            // Advance envelope every 2nd sample.
            if (self.env_counter & 1) == 0 {
                let sl_att = if sl == 15 { 0x3E0 } else { sl << 5 };
                match v.eg_state {
                    1 => {
                        let inc = if ar == 0 { 0 } else { 1u16 << (ar.min(12) >> 1) };
                        v.env_att = v.env_att.saturating_sub(inc.max(1));
                        if v.env_att == 0 {
                            v.eg_state = 2;
                        }
                    }
                    2 => {
                        let eff_dr = if damp { 12 } else { dr };
                        let shift = 11u8.saturating_sub(eff_dr.min(11));
                        if eff_dr > 0 && ((self.env_counter >> 1) & ((1 << shift) - 1)) == 0 {
                            v.env_att = (v.env_att + 2).min(0x3FF);
                        }
                        if v.env_att >= sl_att {
                            v.eg_state = 3;
                        }
                    }
                    3 => {
                        let eff_sr = if damp { 15 } else { sr };
                        let shift = 11u8.saturating_sub(eff_sr.min(11));
                        if eff_sr > 0 && ((self.env_counter >> 1) & ((1 << shift) - 1)) == 0 {
                            v.env_att = (v.env_att + 2).min(0x3FF);
                        }
                        if v.env_att >= 0x3FF {
                            v.eg_state = 0;
                        }
                    }
                    _ => {
                        let eff_rr = if damp { 15 } else { rr };
                        let shift = 10u8.saturating_sub(eff_rr.min(10));
                        if eff_rr > 0 && ((self.env_counter >> 1) & ((1 << shift) - 1)) == 0 {
                            v.env_att = (v.env_att + 4).min(0x3FF);
                        }
                        if v.env_att >= 0x3FF {
                            v.eg_state = 0;
                        }
                    }
                }
            }

            if v.eg_state == 0 || v.env_att >= 0x3E0 {
                continue;
            }

            let sample = i32::from(Self::fetch_voice_sample(v, pcm_rom));
            v.cur_pos = v.cur_pos.wrapping_add(v.step);
            if v.cur_pos >= v.end_pos {
                if v.loop_pos < v.end_pos {
                    v.cur_pos = v.loop_pos + (v.cur_pos - v.end_pos);
                } else {
                    v.eg_state = 0;
                    continue;
                }
            }

            let total_att = (u32::from(v.env_att) + (u32::from(reg_tl) << 2)).min(0x3FF);
            let (pan_l, pan_r) = if pan >= 0 {
                (if pan == 7 { 0x3FF } else { (pan as u32) * 0x20 }, 0)
            } else if pan >= -7 {
                (0, if pan == -7 { 0x3FF } else { ((-pan) as u32) * 0x20 })
            } else {
                (0x3FF, 0x3FF)
            };
            let att_l = (total_att + pan_l).min(0x3FF);
            let att_r = (total_att + pan_r).min(0x3FF);
            // Approximate exponential attenuation: ~3 dB per 32 steps.
            let gain_l = 1024i32 >> (att_l >> 6).min(10);
            let gain_r = 1024i32 >> (att_r >> 6).min(10);
            pcm_l += (sample * gain_l) >> 12;
            pcm_r += (sample * gain_r) >> 12;
        }

        let fm_l_sc = YMF278B_MIX_SCALE[usize::from(self.pcm_regs[0xF8] & 7)];
        let fm_r_sc = YMF278B_MIX_SCALE[usize::from((self.pcm_regs[0xF8] >> 3) & 7)];
        let pcm_l_sc = YMF278B_MIX_SCALE[usize::from(self.pcm_regs[0xF9] & 7)];
        let pcm_r_sc = YMF278B_MIX_SCALE[usize::from((self.pcm_regs[0xF9] >> 3) & 7)];

        let out_l = (i32::from(self.fm_last.0) * fm_l_sc + pcm_l * pcm_l_sc) >> 11;
        let out_r = (i32::from(self.fm_last.1) * fm_r_sc + pcm_r * pcm_r_sc) >> 11;
        (
            out_l.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
            out_r.clamp(i32::from(i16::MIN), i32::from(i16::MAX)) as i16,
        )
    }

    fn state(&mut self, io: &mut StateIo) {
        self.fm.state(io);
        self.address.state(io);
        self.new2_flag.state(io);
        self.next_status_id.state(io);
        io.bytes(&mut self.pcm_regs);
        for v in &mut self.voices {
            v.base_addr.state(io);
            v.loop_pos.state(io);
            v.end_pos.state(io);
            v.cur_pos.state(io);
            v.step.state(io);
            v.format.state(io);
            v.eg_state.state(io);
            v.env_att.state(io);
            v.key_on.state(io);
        }
        self.env_counter.state(io);
        let mut fm_bits = self.fm_accum.to_bits();
        fm_bits.state(io);
        if io.loading() {
            self.fm_accum = f64::from_bits(fm_bits);
        }
        self.fm_last.0.state(io);
        self.fm_last.1.state(io);
    }
}

// ---------------------------------------------------------------------------
// Pre-decoded 16x16x4 packed MSB tile decoder
// ---------------------------------------------------------------------------

fn decode_16x16x4_packed_msb(raw: &[u8]) -> Vec<u8> {
    let tile_count = raw.len() / 128;
    let mut out = vec![0u8; tile_count * 256];
    for t in 0..tile_count {
        let src = &raw[t * 128..(t + 1) * 128];
        let dst = &mut out[t * 256..(t + 1) * 256];
        for (i, &b) in src.iter().enumerate() {
            dst[i * 2] = b >> 4;
            dst[i * 2 + 1] = b & 0x0F;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Buffered sprite entry
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, Default)]
struct BufferedSprite {
    code: u16,
    color: u8,
    flipx: bool,
    flipy: bool,
    x: i32,
    y: i32,
    zoomx: u32,
    zoomy: u32,
    primask: u8,
}

// ---------------------------------------------------------------------------
// Audio backend enum
// ---------------------------------------------------------------------------

enum PsikyoSoundChip {
    Ym2610(Box<Ym2610>),
    Ymf278b(Box<Ymf278b>),
    BootlegOki { oki1: Oki6295, oki2: Option<Oki6295> },
}

// ---------------------------------------------------------------------------
// Shared mutable machine state accessed by 68020 and Z80 buses
// ---------------------------------------------------------------------------

struct PsikyoState {
    cfg: PsikyoConfig,
    // ROMs
    main_rom: Vec<u8>,
    audio_rom: Vec<u8>,
    adpcma_rom: Vec<u8>,
    adpcmb_rom: Vec<u8>,
    ymf_rom: Vec<u8>,
    oki1_rom: Vec<u8>,
    oki2_rom: Vec<u8>,
    spritelut: Vec<u16>,
    sprites_gfx: Vec<u8>,
    sprites_count: usize,
    tiles_gfx: Vec<u8>,
    tiles_count: usize,

    // RAMs
    main_ram: Vec<u8>,          // 0xFE0000..0xFFFFFF (128 KiB)
    spriteram: Vec<u32>,        // 0x400000..0x401FFF (8 KiB = 2048 u32)
    spriteram_buf: Vec<u32>,    // 1-frame buffered copy
    bootleg_sprbuf: Vec<u8>,    // 0x200000..0x200FFF (4 KiB)
    palette_ram: Vec<u16>,      // 4096 xRGB_555 entries
    palette_rgba: Vec<[u8; 4]>, // decoded RGBA8888
    vram: [Vec<u16>; 2],        // 2 x 4096 u16 tiles
    vregs: Vec<u32>,            // 0x804000..0x807FFF (16 KiB = 4096 u32)
    z80_ram: Vec<u8>,           // 2 KiB (sngkace) or 512 B (gunbird+)

    // Video state
    tilemap_bank: [u8; 2],
    sprite_ctrl: u16,
    buffered_sprites: Vec<BufferedSprite>,
    vblank: bool,
    pending_irq: u8,

    // Sound / Z80 state
    sound_chip: PsikyoSoundChip,
    sound_bank: u8,
    soundlatch: u8,
    soundlatch_pending: bool,
    sound_nmi_edge: bool,
    oki_bank: [u8; 2],
    oki1_window: Vec<u8>,
    oki2_window: Vec<u8>,

    // SH404 MCU protection state
    mcu_direction: u8,
    mcu_inlatch: u8,
    mcu_latch1: u8,
    mcu_latch2: u8,
    mcu_latching: u8,
    mcu_control: u8,
    mcu_index: u8,
    mcu_mode: u8,
    mcu_bctrl: u8,
    mcu_status: bool,

    // Input snapshot
    input: FrameInput,
    config: DriverConfig,
}

impl PsikyoState {
    fn rebuild_oki_window(src: &[u8], bank: u8, dst: &mut [u8]) {
        if src.is_empty() {
            dst.fill(0);
            return;
        }
        let low_len = 0x30000.min(src.len());
        dst[..low_len].copy_from_slice(&src[..low_len]);
        let bank_off = 0x30000usize + usize::from(bank) * 0x10000;
        if bank_off < src.len() {
            let copy_len = 0x10000.min(src.len() - bank_off);
            dst[0x30000..0x30000 + copy_len].copy_from_slice(&src[bank_off..bank_off + copy_len]);
            if copy_len < 0x10000 {
                dst[0x30000 + copy_len..0x40000].fill(0);
            }
        } else {
            dst[0x30000..0x40000].fill(0);
        }
    }

    #[inline]
    fn write_palette_word(&mut self, idx: usize, val: u16) {
        let idx = idx & 0x0FFF;
        self.palette_ram[idx] = val;
        self.palette_rgba[idx] = [
            pal5_to_8(((val >> 10) & 0x1F) as u8),
            pal5_to_8(((val >> 5) & 0x1F) as u8),
            pal5_to_8((val & 0x1F) as u8),
            0xFF,
        ];
    }

    fn rebuild_palette(&mut self) {
        for i in 0..4096 {
            let val = self.palette_ram[i];
            self.palette_rgba[i] = [
                pal5_to_8(((val >> 10) & 0x1F) as u8),
                pal5_to_8(((val >> 5) & 0x1F) as u8),
                pal5_to_8((val & 0x1F) as u8),
                0xFF,
            ];
        }
    }

    fn read_p1_p2(&mut self) -> u32 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut val: u32 = 0xFFFF_FFFF;
        // Upper 16 bits: P1 (bits 31..24) + P2 (bits 23..16), active low.
        if p1.has(ArcadePad::UP) {
            val &= !(1 << 31);
        }
        if p1.has(ArcadePad::DOWN) {
            val &= !(1 << 30);
        }
        if p1.has(ArcadePad::RIGHT) {
            val &= !(1 << 29);
        }
        if p1.has(ArcadePad::LEFT) {
            val &= !(1 << 28);
        }
        if p1.has(ArcadePad::BTN1) {
            val &= !(1 << 27);
        }
        if p1.has(ArcadePad::BTN2) {
            val &= !(1 << 26);
        }
        if p1.has(ArcadePad::BTN3) {
            val &= !(1 << 25);
        }
        if p1.has(ArcadePad::START) {
            val &= !(1 << 24);
        }

        if p2.has(ArcadePad::UP) {
            val &= !(1 << 23);
        }
        if p2.has(ArcadePad::DOWN) {
            val &= !(1 << 22);
        }
        if p2.has(ArcadePad::RIGHT) {
            val &= !(1 << 21);
        }
        if p2.has(ArcadePad::LEFT) {
            val &= !(1 << 20);
        }
        if p2.has(ArcadePad::BTN1) {
            val &= !(1 << 19);
        }
        if p2.has(ArcadePad::BTN2) {
            val &= !(1 << 18);
        }
        if p2.has(ArcadePad::BTN3) {
            val &= !(1 << 17);
        }
        if p2.has(ArcadePad::START) {
            val &= !(1 << 16);
        }

        if self.cfg.board != BoardKind::Sngkace {
            // Lower 16 bits: coins, service, tilt, sound NMI status, MCU status, + extra buttons.
            if p1.has(ArcadePad::COIN) {
                val &= !0x0001;
            }
            if p2.has(ArcadePad::COIN) {
                val &= !0x0002;
            }
            if p1.has(ArcadePad::SERVICE) || self.input.service_active {
                val &= !0x0010;
            }
            if p1.has(ArcadePad::TEST) {
                val &= !0x0020;
            }

            // Bit 2: MCU status (toggles on SH404), active high.
            val &= !0x0004;
            if self.cfg.board == BoardKind::S1945Sh404 {
                if self.mcu_status {
                    val |= 0x0004;
                }
                self.mcu_status = !self.mcu_status;
            }

            // Bit 7: Z80 NMI pending (active high on Z80 boards).
            val &= !0x0080;
            if self.cfg.z80_clock > 0 && self.soundlatch_pending {
                val |= 0x0080;
            }

            if self.cfg.has_6_buttons {
                if p1.has(ArcadePad::BTN4) {
                    val &= !0x8000;
                }
                if p1.has(ArcadePad::BTN5) {
                    val &= !0x4000;
                }
                if p1.has(ArcadePad::BTN6) {
                    val &= !0x2000;
                }
                if p2.has(ArcadePad::BTN4) {
                    val &= !0x0800;
                }
                if p2.has(ArcadePad::BTN5) {
                    val &= !0x0400;
                }
                if p2.has(ArcadePad::BTN6) {
                    val &= !0x0200;
                }
            }
        }
        val
    }

    fn read_dsw(&mut self) -> u32 {
        // Default SW1/SW2: flip off (bit 16=1), demo sounds on (bit 17=0), normal diff, 3 lives,
        // 1C_1C coins, service off (bit 23=1).
        let mut val: u32 = 0xFFFD_0000 | (self.cfg.region_dsw_low & 0xFFFF);
        if self.config.free_play {
            val &= !0x000E_0000;
        }
        if self.cfg.board != BoardKind::Sngkace {
            // VBlank bit 7 of DSW.
            let vb_bit = if self.cfg.vblank_active_high { self.vblank } else { !self.vblank };
            if vb_bit {
                val |= 0x0000_0080;
            } else {
                val &= !0x0000_0080;
            }
        }
        if self.cfg.board == BoardKind::S1945Sh404 {
            val = (val & 0xFFFF_000F) | self.read_mcu_data();
        }
        val
    }

    fn read_sngkace_coin(&self) -> u32 {
        let p1 = self.input.pads[0];
        let p2 = self.input.pads[1];
        let mut val: u32 = 0xFF7B_FFFF;
        if self.vblank {
            val &= !0x0000_0001;
        }
        if p1.has(ArcadePad::COIN) {
            val &= !0x0001_0000;
        }
        if p2.has(ArcadePad::COIN) {
            val &= !0x0002_0000;
        }
        if p1.has(ArcadePad::SERVICE) || self.input.service_active {
            val &= !0x0010_0000;
        }
        if p1.has(ArcadePad::TEST) {
            val &= !0x0020_0000;
        }
        if self.soundlatch_pending {
            val |= 0x0080_0000;
        }
        val
    }

    fn read_mcu_data(&mut self) -> u32 {
        let mut res = if (self.mcu_control & 16) != 0 {
            let v = if (self.mcu_latching & 4) != 0 {
                0x0000_FF00
            } else {
                u32::from(self.mcu_latch1) << 8
            };
            self.mcu_latching |= 4;
            v
        } else {
            let v = if (self.mcu_latching & 1) != 0 {
                0x0000_FF00
            } else {
                u32::from(self.mcu_latch2) << 8
            };
            self.mcu_latching |= 1;
            v
        };
        res |= u32::from(self.mcu_bctrl & 0xF0);
        res
    }

    fn write_mcu_command(&mut self, data: u8) {
        let cmd = u16::from(data) | if self.mcu_direction != 0 { 0x100 } else { 0 };
        match cmd {
            0x11C => {
                self.mcu_latching = 5;
                self.mcu_index = self.mcu_inlatch;
            }
            0x013 => {
                self.mcu_latching = 1;
                if self.cfg.mcu_table != McuTableKind::None {
                    self.mcu_latch1 = self.cfg.mcu_table.lookup(self.mcu_index);
                }
            }
            0x113 => {
                self.mcu_mode = self.mcu_inlatch;
                if self.mcu_mode == 1 {
                    self.mcu_latching &= !1;
                    self.mcu_latch2 = 0x55;
                } else {
                    self.mcu_latching = (self.mcu_latching & !1) | 2;
                }
                self.mcu_latching &= !4;
                self.mcu_latch1 = self.mcu_inlatch;
            }
            0x010 | 0x110 => {
                self.mcu_latching |= 4;
            }
            _ => {}
        }
    }

    fn capture_sprites(&mut self) {
        self.sprite_ctrl = (self.spriteram_buf[0x1FFE / 4] & 0xFFFF) as u16;
        self.buffered_sprites.clear();
        if (self.sprite_ctrl & 1) != 0 {
            return;
        }
        const PRI: [u8; 4] = [0, 0xFC, 0xFF, 0xFF];
        let lut_mask = self.spritelut.len().saturating_sub(1);

        for offs in 0..((0x800 - 2) / 2) {
            let word32 = self.spriteram_buf[0x1800 / 4 + (offs >> 1)];
            let sprite =
                if (offs & 1) == 0 { (word32 >> 16) as u16 } else { (word32 & 0xFFFF) as u16 };
            if sprite == 0xFFFF {
                break;
            }
            let idx = (usize::from(sprite) % 0x300) * 2;
            let w0 = self.spriteram_buf[idx];
            let w1 = self.spriteram_buf[idx + 1];

            let mut y = (w0 >> 16) as i32;
            let mut x = (w0 & 0xFFFF) as i32;
            let attr = (w1 >> 16) as u16;
            let mut code = w1 & 0x1_FFFF;

            let flipx = (attr & 0x4000) != 0;
            let flipy = (attr & 0x8000) != 0;

            let mut zoomx = ((x as u32) & 0xF000) >> 12;
            let mut zoomy = ((y as u32) & 0xF000) >> 12;
            let nx = (((x as u32) & 0x0E00) >> 9) + 1;
            let ny = (((y as u32) & 0x0E00) >> 9) + 1;
            x &= 0x01FF;
            y = (y & 0x00FF) - (y & 0x0100);
            if x >= 0x180 {
                x -= 0x200;
            }

            x += ((nx * zoomx + 2) / 4) as i32;
            y += ((ny * zoomy + 2) / 4) as i32;
            zoomx = 32 - zoomx;
            zoomy = 32 - zoomy;

            let color = (attr >> 8) as u8;
            let primask = PRI[usize::from((attr & 0x00C0) >> 6)];
            let zx16 = zoomx << 11;
            let zy16 = zoomy << 11;

            for dy_step in 0..ny {
                let dy = if flipy { (ny - 1 - dy_step) as i32 } else { dy_step as i32 };
                for dx_step in 0..nx {
                    let dx = if flipx { (nx - 1 - dx_step) as i32 } else { dx_step as i32 };
                    let lut_code = if self.spritelut.is_empty() {
                        (code & 0xFFFF) as u16
                    } else {
                        self.spritelut[(code as usize) & lut_mask]
                    };
                    let sx = if zoomx == 32 { x + dx * 16 } else { x + (dx * zoomx as i32) / 2 };
                    let sy = if zoomy == 32 { y + dy * 16 } else { y + (dy * zoomy as i32) / 2 };
                    self.buffered_sprites.push(BufferedSprite {
                        code: lut_code,
                        color,
                        flipx,
                        flipy,
                        x: sx,
                        y: sy,
                        zoomx: zx16,
                        zoomy: zy16,
                        primask,
                    });
                    code = code.wrapping_add(1);
                }
            }
        }
    }

    #[inline]
    fn vram_tile_index(tmap_size: u8, col: usize, row: usize) -> usize {
        let idx = match tmap_size & 3 {
            0 => (col & 0x3F) | ((row & 0x3F) << 6) | ((col & 0xC0) << 6) | ((row & 0x40) << 8),
            1 => (col & 0x7F) | ((row & 0x1F) << 7) | ((col & 0x80) << 5) | ((row & 0x60) << 8),
            2 => (col & 0xFF) | ((row & 0x0F) << 8) | ((row & 0x70) << 8),
            _ => (col & 0x1F) | ((row & 0x7F) << 5) | ((col & 0xE0) << 7),
        };
        idx & 0x0FFF
    }

    fn render_frame(&mut self, fb: &mut [u8], prio_buf: &mut [u8]) {
        let scrollx = [self.vregs[0x406 / 4], self.vregs[0x40E / 4]];
        let scrolly = [self.vregs[0x402 / 4], self.vregs[0x40A / 4]];
        let layer_ctrl = [self.vregs[0x412 / 4], self.vregs[0x416 / 4]];

        if self.cfg.ka302c_banking {
            self.tilemap_bank[0] = ((layer_ctrl[0] & 0x400) >> 10) as u8;
            self.tilemap_bank[1] = ((layer_ctrl[1] & 0x400) >> 10) as u8;
        }

        let bg_idx = if (layer_ctrl[0] & 8) != 0 { 0x800 } else { 0x80F };
        let bg_rgba = self.palette_rgba[bg_idx];
        let fb_pixels = fb.as_chunks_mut::<4>().0;
        fb_pixels.fill(bg_rgba);
        prio_buf.fill(0);

        // Draw tilemap layers 0 (prio 1) and 1 (prio 2).
        if self.tiles_count > 0 {
            for layer in 0..2 {
                let ctrl = layer_ctrl[layer];
                if (ctrl & 1) != 0 {
                    continue; // layer disabled
                }
                let opaque = (ctrl & 2) != 0;
                let trans_pen: u8 = if (ctrl & 8) != 0 { 0 } else { 15 };
                let tmap_size = ((ctrl >> 6) & 3) as u8;
                let rowscroll_en = (ctrl & 0x0300) != 0;
                let tile_rowscroll = ((ctrl & 0x0200) >> 7) as usize; // 0 or 4
                let bank_base = usize::from(self.tilemap_bank[layer]) * 0x2000;
                let pal_layer_off = 0x800 + layer * 0x400;
                let prio_bit: u8 = if layer == 0 { 1 } else { 2 };
                let sy_base = scrolly[layer] as usize;
                let sx_base = scrollx[layer] as usize;
                let vram = &self.vram[layer];

                for sy in 0..SCREEN_H {
                    let row_x_extra = if rowscroll_en {
                        let rs_idx = (layer * 0x200) / 2 + (sy >> tile_rowscroll);
                        let word32 = self.vregs[rs_idx >> 1];
                        let w16 = if (rs_idx & 1) == 0 {
                            (word32 >> 16) as u16
                        } else {
                            (word32 & 0xFFFF) as u16
                        };
                        usize::from(w16)
                    } else {
                        0
                    };
                    let map_y = (sy + sy_base) & 0x07FF;
                    let tile_row = (map_y >> 4) & 0x7F;
                    let tile_y = map_y & 15;
                    let row_dst = sy * SCREEN_W;

                    let mut sx = 0usize;
                    while sx < SCREEN_W {
                        let map_x = (sx + sx_base + row_x_extra) & 0x0FFF;
                        let tile_col = (map_x >> 4) & 0xFF;
                        let tile_x = map_x & 15;
                        let span = (16 - tile_x).min(SCREEN_W - sx);

                        let entry = vram[Self::vram_tile_index(tmap_size, tile_col, tile_row)];
                        let tile_code =
                            (usize::from(entry & 0x1FFF) + bank_base) % self.tiles_count;
                        let pal_base = pal_layer_off + usize::from((entry >> 13) & 7) * 16;
                        let tile_row_off = tile_code * 256 + tile_y * 16 + tile_x;
                        let tile_src = &self.tiles_gfx[tile_row_off..tile_row_off + span];
                        let dst_pix = &mut fb_pixels[row_dst + sx..row_dst + sx + span];
                        let dst_pri = &mut prio_buf[row_dst + sx..row_dst + sx + span];

                        if opaque {
                            for i in 0..span {
                                let pen = usize::from(tile_src[i]);
                                dst_pix[i] = self.palette_rgba[(pal_base + pen) & 0x0FFF];
                                dst_pri[i] = prio_bit;
                            }
                        } else {
                            for i in 0..span {
                                let pen = tile_src[i];
                                if pen != trans_pen {
                                    dst_pix[i] =
                                        self.palette_rgba[(pal_base + usize::from(pen)) & 0x0FFF];
                                    dst_pri[i] = prio_bit;
                                }
                            }
                        }
                        sx += span;
                    }
                }
            }
        }

        // Draw buffered sprites in reverse order (painter's algorithm with priority buffer).
        if self.sprites_count == 0 {
            return;
        }
        let mut trans_mask: u16 = 0;
        if (self.sprite_ctrl & 4) != 0 {
            trans_mask |= 1 << 0;
        }
        if (self.sprite_ctrl & 8) != 0 {
            trans_mask |= 1 << 15;
        }

        for sp in self.buffered_sprites.iter().rev() {
            let code = usize::from(sp.code) % self.sprites_count;
            let pal_base = usize::from(sp.color & 0x1F) * 16;
            let mask = u32::from(sp.primask) | 0x8000_0000;
            let gfx = &self.sprites_gfx[code * 256..(code + 1) * 256];

            if sp.zoomx == 0x10000 && sp.zoomy == 0x10000 {
                // Fast unzoomed 16x16 path.
                let x0 = sp.x;
                let y0 = sp.y;
                if x0 >= SCREEN_W as i32 || y0 >= SCREEN_H as i32 || x0 + 16 <= 0 || y0 + 16 <= 0 {
                    continue;
                }
                let start_y = (-y0).max(0) as usize;
                let end_y = (SCREEN_H as i32 - y0).min(16) as usize;
                let start_x = (-x0).max(0) as usize;
                let end_x = (SCREEN_W as i32 - x0).min(16) as usize;

                for dy in start_y..end_y {
                    let src_y = if sp.flipy { 15 - dy } else { dy };
                    let dst_y = (y0 + dy as i32) as usize;
                    let row_off = dst_y * SCREEN_W;
                    let gfx_row = &gfx[src_y * 16..src_y * 16 + 16];
                    for dx in start_x..end_x {
                        let src_x = if sp.flipx { 15 - dx } else { dx };
                        let pen = gfx_row[src_x];
                        if (trans_mask & (1u16 << pen)) != 0 {
                            continue;
                        }
                        let dst_idx = row_off + (x0 + dx as i32) as usize;
                        let p = prio_buf[dst_idx] & 31;
                        if ((1u32 << p) & mask) == 0 {
                            fb_pixels[dst_idx] =
                                self.palette_rgba[(pal_base + usize::from(pen)) & 0x0FFF];
                        }
                        prio_buf[dst_idx] = 31;
                    }
                }
            } else {
                // Zoomed sprite path with stack tx_lut.
                let dst_w = ((16 * sp.zoomx + 0x8000) >> 16) as i32;
                let dst_h = ((16 * sp.zoomy + 0x8000) >> 16) as i32;
                if dst_w <= 0 || dst_h <= 0 {
                    continue;
                }
                let x0 = sp.x;
                let y0 = sp.y;
                if x0 >= SCREEN_W as i32
                    || y0 >= SCREEN_H as i32
                    || x0 + dst_w <= 0
                    || y0 + dst_h <= 0
                {
                    continue;
                }
                let start_y = (-y0).max(0);
                let end_y = (SCREEN_H as i32 - y0).min(dst_h);
                let start_x = (-x0).max(0);
                let end_x = (SCREEN_W as i32 - x0).min(dst_w);
                let span_x = (end_x - start_x) as usize;
                if span_x == 0 || span_x > 32 {
                    continue;
                }

                let mut tx_lut = [0u8; 32];
                for (i, slot) in tx_lut[..span_x].iter_mut().enumerate() {
                    let dx = start_x + i as i32;
                    let sx = ((dx * 16) / dst_w).clamp(0, 15) as u8;
                    *slot = if sp.flipx { 15 - sx } else { sx };
                }

                for dy in start_y..end_y {
                    let sy = ((dy * 16) / dst_h).clamp(0, 15) as usize;
                    let src_y = if sp.flipy { 15 - sy } else { sy };
                    let dst_y = (y0 + dy) as usize;
                    let row_off = dst_y * SCREEN_W;
                    let gfx_row = &gfx[src_y * 16..src_y * 16 + 16];
                    for (i, &src_x) in tx_lut[..span_x].iter().enumerate() {
                        let pen = gfx_row[usize::from(src_x)];
                        if (trans_mask & (1u16 << pen)) != 0 {
                            continue;
                        }
                        let dst_idx = row_off + (x0 + start_x + i as i32) as usize;
                        let p = prio_buf[dst_idx] & 31;
                        if ((1u32 << p) & mask) == 0 {
                            fb_pixels[dst_idx] =
                                self.palette_rgba[(pal_base + usize::from(pen)) & 0x0FFF];
                        }
                        prio_buf[dst_idx] = 31;
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// 68EC020 Main Bus
// ---------------------------------------------------------------------------

struct PsikyoMainBus<'a> {
    st: &'a mut PsikyoState,
}

impl PsikyoMainBus<'_> {
    #[inline]
    fn read_io_u32(&mut self, offset: u32) -> u32 {
        match self.st.cfg.board {
            BoardKind::Sngkace => match offset {
                0 => self.st.read_p1_p2(),
                1 => self.st.read_dsw(),
                2 => self.st.read_sngkace_coin(),
                _ => 0,
            },
            BoardKind::S1945Sh404 => match offset {
                0 => self.st.read_p1_p2(),
                1 => self.st.read_dsw(),
                2 => u32::from(self.st.mcu_latching | 0x08) << 24,
                _ => 0,
            },
            _ => match offset {
                0 => self.st.read_p1_p2(),
                1 => self.st.read_dsw(),
                _ => 0,
            },
        }
    }
}

impl M68020Bus for PsikyoMainBus<'_> {
    #[inline(always)]
    fn fetch_u16(&mut self, addr: u32, _at: u64) -> u16 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x10_0000 {
            let off = a as usize;
            if off + 1 < self.st.main_rom.len() {
                return read_be16(&self.st.main_rom, off);
            }
        } else if a >= 0xFE_0000 {
            return read_be16(&self.st.main_ram, (a - 0xFE_0000) as usize);
        }
        self.read_u16(addr, _at)
    }

    #[inline(always)]
    fn fetch_u32(&mut self, addr: u32, _at: u64) -> u32 {
        let a = addr & 0x00FF_FFFF;
        if a < 0x10_0000 {
            let off = a as usize;
            if off + 3 < self.st.main_rom.len() {
                return read_be32(&self.st.main_rom, off);
            }
        } else if a >= 0xFE_0000 {
            return read_be32(&self.st.main_ram, (a - 0xFE_0000) as usize);
        }
        self.read_u32(addr, _at)
    }

    #[inline]
    fn read_u8(&mut self, addr: u32, _at: u64) -> u8 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x0F_FFFF => self.st.main_rom.get(a as usize).copied().unwrap_or(0),
            0x20_0000..=0x20_0FFF => self.st.bootleg_sprbuf[(a - 0x20_0000) as usize],
            0x40_0000..=0x40_1FFF => read_u8_from_u32(&self.st.spriteram, (a - 0x40_0000) as usize),
            0x60_0000..=0x60_5FFF => {
                let pbase = self.st.cfg.palette_base;
                if a >= pbase && a < pbase + 0x2000 {
                    let rel = (a - pbase) as usize;
                    let w = self.st.palette_ram[rel >> 1];
                    if (rel & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
                } else {
                    0
                }
            }
            0x80_0000..=0x80_1FFF => {
                let rel = (a - 0x80_0000) as usize;
                let w = self.st.vram[0][rel >> 1];
                if (rel & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x80_2000..=0x80_3FFF => {
                let rel = (a - 0x80_2000) as usize;
                let w = self.st.vram[1][rel >> 1];
                if (rel & 1) == 0 { (w >> 8) as u8 } else { w as u8 }
            }
            0x80_4000..=0x80_7FFF => read_u8_from_u32(&self.st.vregs, (a - 0x80_4000) as usize),
            0xC0_0000..=0xC0_000B => {
                if self.st.cfg.board == BoardKind::S1945Sh404 && a == 0xC0_0008 {
                    return self.st.mcu_latching | 0x08;
                }
                let word = self.read_io_u32((a - 0xC0_0000) >> 2);
                ((word >> (24 - ((a & 3) * 8))) & 0xFF) as u8
            }
            0xC0_0014 if self.st.cfg.board == BoardKind::TengaiBl => {
                if let PsikyoSoundChip::BootlegOki { oki1, .. } = &self.st.sound_chip {
                    oki1.read_status()
                } else {
                    0xFF
                }
            }
            0xC0_0018 if matches!(self.st.cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) => {
                match &self.st.sound_chip {
                    PsikyoSoundChip::BootlegOki { oki1, oki2 } => {
                        if self.st.cfg.board == BoardKind::TengaiBl {
                            oki2.as_ref().map_or(0xFF, Oki6295::read_status)
                        } else {
                            oki1.read_status()
                        }
                    }
                    _ => 0xFF,
                }
            }
            0xFE_0000..=0xFF_FFFF => self.st.main_ram[(a - 0xFE_0000) as usize],
            _ => 0,
        }
    }

    #[inline]
    fn read_u16(&mut self, addr: u32, at: u64) -> u16 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x0F_FFFE if (a & 1) == 0 => {
                let off = a as usize;
                if off + 1 < self.st.main_rom.len() { read_be16(&self.st.main_rom, off) } else { 0 }
            }
            0xFE_0000..=0xFF_FFFE if (a & 1) == 0 => {
                read_be16(&self.st.main_ram, (a - 0xFE_0000) as usize)
            }
            0x40_0000..=0x40_1FFE if (a & 1) == 0 => {
                read_u16_from_u32(&self.st.spriteram, (a - 0x40_0000) as usize)
            }
            0x80_0000..=0x80_1FFE if (a & 1) == 0 => {
                self.st.vram[0][((a - 0x80_0000) >> 1) as usize]
            }
            0x80_2000..=0x80_3FFE if (a & 1) == 0 => {
                self.st.vram[1][((a - 0x80_2000) >> 1) as usize]
            }
            0x80_4000..=0x80_7FFE if (a & 1) == 0 => {
                read_u16_from_u32(&self.st.vregs, (a - 0x80_4000) as usize)
            }
            0xC0_0000..=0xC0_000A if (a & 1) == 0 => {
                let word = self.read_io_u32((a - 0xC0_0000) >> 2);
                if (a & 2) == 0 { (word >> 16) as u16 } else { word as u16 }
            }
            _ => {
                let hi = u16::from(self.read_u8(addr, at));
                let lo = u16::from(self.read_u8(addr.wrapping_add(1), at));
                (hi << 8) | lo
            }
        }
    }

    #[inline]
    fn read_u32(&mut self, addr: u32, at: u64) -> u32 {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x00_0000..=0x0F_FFFC if (a & 3) == 0 => {
                let off = a as usize;
                if off + 3 < self.st.main_rom.len() { read_be32(&self.st.main_rom, off) } else { 0 }
            }
            0xFE_0000..=0xFF_FFFC if (a & 3) == 0 => {
                read_be32(&self.st.main_ram, (a - 0xFE_0000) as usize)
            }
            0x40_0000..=0x40_1FFC if (a & 3) == 0 => {
                self.st.spriteram[((a - 0x40_0000) >> 2) as usize]
            }
            0x80_4000..=0x80_7FFC if (a & 3) == 0 => self.st.vregs[((a - 0x80_4000) >> 2) as usize],
            0xC0_0000 | 0xC0_0004 | 0xC0_0008 => self.read_io_u32((a - 0xC0_0000) >> 2),
            _ => {
                let hi = u32::from(self.read_u16(addr, at));
                let lo = u32::from(self.read_u16(addr.wrapping_add(2), at));
                (hi << 16) | lo
            }
        }
    }

    #[inline]
    fn write_u8(&mut self, addr: u32, val: u8, _at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0x20_0000..=0x20_0FFF => self.st.bootleg_sprbuf[(a - 0x20_0000) as usize] = val,
            0x40_0000..=0x40_1FFF => {
                write_u8_to_u32(&mut self.st.spriteram, (a - 0x40_0000) as usize, val);
            }
            0x60_0000..=0x60_5FFF => {
                let pbase = self.st.cfg.palette_base;
                if a >= pbase && a < pbase + 0x2000 {
                    let rel = (a - pbase) as usize;
                    let cur = self.st.palette_ram[rel >> 1];
                    let next = if (rel & 1) == 0 {
                        (cur & 0x00FF) | (u16::from(val) << 8)
                    } else {
                        (cur & 0xFF00) | u16::from(val)
                    };
                    self.st.write_palette_word(rel >> 1, next);
                }
            }
            0x80_0000..=0x80_1FFF => {
                let rel = (a - 0x80_0000) as usize;
                let w = &mut self.st.vram[0][rel >> 1];
                *w = if (rel & 1) == 0 {
                    (*w & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (*w & 0xFF00) | u16::from(val)
                };
            }
            0x80_2000..=0x80_3FFF => {
                let rel = (a - 0x80_2000) as usize;
                let w = &mut self.st.vram[1][rel >> 1];
                *w = if (rel & 1) == 0 {
                    (*w & 0x00FF) | (u16::from(val) << 8)
                } else {
                    (*w & 0xFF00) | u16::from(val)
                };
            }
            0x80_4000..=0x80_7FFF => {
                write_u8_to_u32(&mut self.st.vregs, (a - 0x80_4000) as usize, val);
            }
            0xC0_0006 if self.st.cfg.board == BoardKind::S1945Sh404 => {
                self.st.mcu_inlatch = val;
            }
            0xC0_0007 if self.st.cfg.board == BoardKind::S1945Sh404 => {
                self.st.tilemap_bank[1] = (val >> 6) & 3;
                self.st.tilemap_bank[0] = (val >> 4) & 3;
                self.st.mcu_bctrl = val;
            }
            0xC0_0008 if self.st.cfg.board == BoardKind::S1945Sh404 => {
                self.st.mcu_control = val;
            }
            0xC0_0009 if self.st.cfg.board == BoardKind::S1945Sh404 => {
                self.st.mcu_direction = val;
            }
            0xC0_000B if self.st.cfg.board == BoardKind::S1945Sh404 => {
                self.st.write_mcu_command(val);
            }
            0xC0_0010..=0xC0_0013 if a == self.st.cfg.soundlatch_addr => {
                self.st.soundlatch = val;
                if !self.st.soundlatch_pending {
                    self.st.sound_nmi_edge = true;
                }
                self.st.soundlatch_pending = true;
            }
            0xC0_0014 if self.st.cfg.board == BoardKind::TengaiBl => {
                if let PsikyoSoundChip::BootlegOki { oki1, .. } = &mut self.st.sound_chip {
                    oki1.write(val, &self.st.oki1_window);
                }
            }
            0xC0_0015 if self.st.cfg.board == BoardKind::TengaiBl => {
                if val < 5 {
                    self.st.oki_bank[0] = val;
                    PsikyoState::rebuild_oki_window(
                        &self.st.oki1_rom,
                        val,
                        &mut self.st.oki1_window,
                    );
                }
            }
            0xC0_0018 if matches!(self.st.cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) => {
                if let PsikyoSoundChip::BootlegOki { oki1, oki2 } = &mut self.st.sound_chip {
                    if self.st.cfg.board == BoardKind::TengaiBl {
                        if let Some(o2) = oki2 {
                            o2.write(val, &self.st.oki2_window);
                        }
                    } else {
                        oki1.write(val, &self.st.oki1_window);
                    }
                }
            }
            0xC0_0019 if matches!(self.st.cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) => {
                if val < 5 {
                    if self.st.cfg.board == BoardKind::TengaiBl {
                        self.st.oki_bank[1] = val;
                        PsikyoState::rebuild_oki_window(
                            &self.st.oki2_rom,
                            val,
                            &mut self.st.oki2_window,
                        );
                    } else {
                        self.st.oki_bank[0] = val;
                        PsikyoState::rebuild_oki_window(
                            &self.st.oki1_rom,
                            val,
                            &mut self.st.oki1_window,
                        );
                    }
                }
            }
            0xFE_0000..=0xFF_FFFF => self.st.main_ram[(a - 0xFE_0000) as usize] = val,
            _ => {}
        }
    }

    #[inline]
    fn write_u16(&mut self, addr: u32, val: u16, at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0xFE_0000..=0xFF_FFFE if (a & 1) == 0 => {
                write_be16(&mut self.st.main_ram, (a - 0xFE_0000) as usize, val);
            }
            0x40_0000..=0x40_1FFE if (a & 1) == 0 => {
                write_u16_to_u32(&mut self.st.spriteram, (a - 0x40_0000) as usize, val);
            }
            0x60_0000..=0x60_5FFE if (a & 1) == 0 => {
                let pbase = self.st.cfg.palette_base;
                if a >= pbase && a < pbase + 0x2000 {
                    self.st.write_palette_word(((a - pbase) >> 1) as usize, val);
                }
            }
            0x80_0000..=0x80_1FFE if (a & 1) == 0 => {
                self.st.vram[0][((a - 0x80_0000) >> 1) as usize] = val;
            }
            0x80_2000..=0x80_3FFE if (a & 1) == 0 => {
                self.st.vram[1][((a - 0x80_2000) >> 1) as usize] = val;
            }
            0x80_4000..=0x80_7FFE if (a & 1) == 0 => {
                write_u16_to_u32(&mut self.st.vregs, (a - 0x80_4000) as usize, val);
            }
            _ => {
                self.write_u8(addr, (val >> 8) as u8, at);
                self.write_u8(addr.wrapping_add(1), val as u8, at);
            }
        }
    }

    #[inline]
    fn write_u32(&mut self, addr: u32, val: u32, at: u64) {
        let a = addr & 0x00FF_FFFF;
        match a {
            0xFE_0000..=0xFF_FFFC if (a & 3) == 0 => {
                write_be32(&mut self.st.main_ram, (a - 0xFE_0000) as usize, val);
            }
            0x40_0000..=0x40_1FFC if (a & 3) == 0 => {
                self.st.spriteram[((a - 0x40_0000) >> 2) as usize] = val;
            }
            0x60_0000..=0x60_5FFC if (a & 3) == 0 => {
                let pbase = self.st.cfg.palette_base;
                if a >= pbase && a < pbase + 0x2000 {
                    let idx = ((a - pbase) >> 1) as usize;
                    self.st.write_palette_word(idx, (val >> 16) as u16);
                    self.st.write_palette_word(idx + 1, val as u16);
                }
            }
            0x80_4000..=0x80_7FFC if (a & 3) == 0 => {
                self.st.vregs[((a - 0x80_4000) >> 2) as usize] = val;
            }
            _ => {
                self.write_u16(addr, (val >> 16) as u16, at);
                self.write_u16(addr.wrapping_add(2), val as u16, at);
            }
        }
    }

    #[inline(always)]
    fn ipl(&mut self, _at: u64) -> u8 {
        self.st.pending_irq
    }

    #[inline(always)]
    fn next_interrupt(&mut self, _at: u64) -> u64 {
        // The level changes only between runs (with `invalidate_irq_cache`) and on acknowledge; a
        // masked level is looked at again when `SR` changes.
        u64::MAX
    }

    #[inline(always)]
    fn acknowledge_irq(&mut self, _level: u8, _at: u64) -> Option<u8> {
        self.st.pending_irq = 0;
        None
    }

    #[inline(always)]
    fn write_may_affect_ipl(&self, _addr: u32) -> bool {
        false
    }

    /// The program ROM and the main RAM (MAME `psikyo.cpp` `psikyo_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0x00_0000..=0x0F_FFFF | 0xFE_0000..=0xFF_FFFF)
    }

    fn write_is_plain(&self, addr: u32) -> bool {
        matches!(addr & 0x00FF_FFFF, 0xFE_0000..=0xFF_FFFF)
    }
}

// ---------------------------------------------------------------------------
// Z80 Sound Bus
// ---------------------------------------------------------------------------

struct PsikyoZ80Bus<'a> {
    st: &'a mut PsikyoState,
}

impl Z80Bus for PsikyoZ80Bus<'_> {
    #[inline]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let a = usize::from(address);
        if self.st.cfg.board == BoardKind::Sngkace {
            match address {
                0x0000..=0x77FF => self.st.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x7800..=0x7FFF => self.st.z80_ram[a - 0x7800],
                0x8000..=0xFFFF => {
                    let off = usize::from(self.st.sound_bank & 3) * 0x8000 + (a - 0x8000);
                    self.st.audio_rom.get(off).copied().unwrap_or(0xFF)
                }
            }
        } else {
            match address {
                0x0000..=0x7FFF => self.st.audio_rom.get(a).copied().unwrap_or(0xFF),
                0x8000..=0x81FF => self.st.z80_ram[a - 0x8000],
                0x8200..=0xFFFF => {
                    let off = 0x200 + usize::from(self.st.sound_bank & 3) * 0x8000 + (a - 0x8200);
                    self.st.audio_rom.get(off).copied().unwrap_or(0xFF)
                }
            }
        }
    }

    #[inline]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let a = usize::from(address);
        if self.st.cfg.board == BoardKind::Sngkace {
            if (0x7800..=0x7FFF).contains(&address) {
                self.st.z80_ram[a - 0x7800] = value;
            }
        } else if (0x8000..=0x81FF).contains(&address) {
            self.st.z80_ram[a - 0x8000] = value;
        }
    }

    fn input(&mut self, port: u16, _at: u64) -> u8 {
        let p = (port & 0xFF) as u8;
        match self.st.cfg.board {
            BoardKind::Sngkace => match p {
                0x00..=0x03 => {
                    if let PsikyoSoundChip::Ym2610(ym) = &self.st.sound_chip {
                        ym.read_port(p)
                    } else {
                        0xFF
                    }
                }
                0x08 => self.st.soundlatch,
                _ => 0xFF,
            },
            BoardKind::Gunbird | BoardKind::Btlkroad | BoardKind::S1945n => match p {
                0x04..=0x07 => {
                    if let PsikyoSoundChip::Ym2610(ym) = &self.st.sound_chip {
                        ym.read_port(p - 0x04)
                    } else {
                        0xFF
                    }
                }
                0x08 => self.st.soundlatch,
                _ => 0xFF,
            },
            BoardKind::S1945Sh404 => match p {
                0x08..=0x0D => {
                    if let PsikyoSoundChip::Ymf278b(ymf) = &mut self.st.sound_chip {
                        ymf.read(p - 0x08, &self.st.ymf_rom)
                    } else {
                        0xFF
                    }
                }
                0x10 => self.st.soundlatch,
                _ => 0xFF,
            },
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, _at: u64) -> u32 {
        let p = (port & 0xFF) as u8;
        match self.st.cfg.board {
            BoardKind::Sngkace => match p {
                0x00..=0x03 => {
                    if let PsikyoSoundChip::Ym2610(ym) = &mut self.st.sound_chip {
                        ym.write_port(p, value);
                    }
                }
                0x04 => self.st.sound_bank = value & 3,
                0x0C => self.st.soundlatch_pending = false,
                _ => {}
            },
            BoardKind::Gunbird | BoardKind::Btlkroad | BoardKind::S1945n => match p {
                0x00 => self.st.sound_bank = (value >> 4) & 3,
                0x04..=0x07 => {
                    if let PsikyoSoundChip::Ym2610(ym) = &mut self.st.sound_chip {
                        ym.write_port(p - 0x04, value);
                    }
                }
                0x0C => self.st.soundlatch_pending = false,
                _ => {}
            },
            BoardKind::S1945Sh404 => match p {
                0x00 => self.st.sound_bank = (value >> 4) & 3,
                0x08..=0x0D => {
                    if let PsikyoSoundChip::Ymf278b(ymf) = &mut self.st.sound_chip {
                        ymf.write(p - 0x08, value, &self.st.ymf_rom);
                    }
                }
                0x18 => self.st.soundlatch_pending = false,
                _ => {}
            },
            _ => {}
        }
        0
    }

    #[inline]
    fn int(&mut self, _at: u64) -> bool {
        match &self.st.sound_chip {
            PsikyoSoundChip::Ym2610(ym) => ym.irq(),
            PsikyoSoundChip::Ymf278b(ymf) => ymf.irq(),
            PsikyoSoundChip::BootlegOki { .. } => false,
        }
    }

    #[inline]
    fn next_interrupt(&mut self, at: u64) -> u64 {
        if self.int(at) { at } else { u64::MAX }
    }

    #[inline]
    fn nmi(&mut self, _at: u64) -> bool {
        if self.st.sound_nmi_edge {
            self.st.sound_nmi_edge = false;
            true
        } else {
            false
        }
    }

    #[inline]
    fn next_nmi(&mut self, at: u64) -> u64 {
        if self.st.sound_nmi_edge { at } else { u64::MAX }
    }
}

// ---------------------------------------------------------------------------
// Public ArcadeDriver implementation
// ---------------------------------------------------------------------------

/// Psikyo SH201B / KA302C / SH403 / SH404 arcade driver.
pub struct PsikyoDriver {
    desc: &'static RomSetDesc,
    main_cpu: M68020Cpu,
    z80: Option<Z80Cpu>,
    state: PsikyoState,
    fb: Vec<u8>,
    prio_buf: Vec<u8>,
    mixer: AudioMixer,
    raw_audio: Vec<i16>,
    audio_accum: f64,
}

impl PsikyoDriver {
    /// Instantiates a Psikyo arcade driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the required `maincpu` ROM region is missing.
    pub fn new(roms: &LoadedRomSet) -> Result<Self, String> {
        let desc = roms.desc;
        let cfg = config_for_shortname(desc.shortname);
        let main_rom = roms.require_region("maincpu")?.to_vec();
        let audio_rom = roms.region("audiocpu").unwrap_or(&[]).to_vec();
        let mut adpcma_rom = roms.region("ymsnd:adpcma").unwrap_or(&[]).to_vec();
        let adpcmb_rom = roms.region("ymsnd:adpcmb").unwrap_or(&[]).to_vec();
        let ymf_rom = roms.region("ymf").unwrap_or(&[]).to_vec();
        let oki1_rom = roms.region("oki1").unwrap_or(&[]).to_vec();
        let oki2_rom = roms.region("oki2").unwrap_or(&[]).to_vec();

        // Bit 6 and 7 swap on SH201B ADPCM-A samples (`init_sngkace`).
        if cfg.board == BoardKind::Sngkace {
            for b in &mut adpcma_rom {
                let x = *b;
                *b = ((x & 0x40) << 1) | ((x & 0x80) >> 1) | (x & 0x3F);
            }
        }

        let lut_raw = roms.region("spritelut").unwrap_or(&[]);
        let mut spritelut = Vec::with_capacity(lut_raw.len() / 2);
        for chunk in lut_raw.as_chunks::<2>().0 {
            spritelut.push(u16::from_le_bytes(*chunk));
        }

        let sprites_gfx = decode_16x16x4_packed_msb(roms.region("sprites").unwrap_or(&[]));
        let sprites_count = sprites_gfx.len() / 256;
        let tiles_gfx = decode_16x16x4_packed_msb(roms.region("tiles").unwrap_or(&[]));
        let tiles_count = tiles_gfx.len() / 256;

        let sound_chip = match cfg.board {
            BoardKind::Sngkace | BoardKind::Gunbird | BoardKind::Btlkroad | BoardKind::S1945n => {
                // One speaker takes the SSG once and both sides.
                let mut ym = Ym2610::new();
                ym.set_ssg_level(route(0.50, YM2610_SSG));
                ym.set_adpcm_a_level(route(1.0, YM2610_ADPCM_A));
                PsikyoSoundChip::Ym2610(Box::new(ym))
            }
            BoardKind::S1945Sh404 => PsikyoSoundChip::Ymf278b(Box::new(Ymf278b::new())),
            BoardKind::S1945Bl => {
                PsikyoSoundChip::BootlegOki { oki1: Oki6295::new(false), oki2: None }
            }
            BoardKind::TengaiBl => PsikyoSoundChip::BootlegOki {
                oki1: Oki6295::new(false),
                oki2: Some(Oki6295::new(false)),
            },
        };

        let mut oki1_window = vec![0u8; 0x40000];
        let mut oki2_window = vec![0u8; 0x40000];
        if matches!(cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) {
            PsikyoState::rebuild_oki_window(&oki1_rom, 0, &mut oki1_window);
            if cfg.board == BoardKind::TengaiBl {
                PsikyoState::rebuild_oki_window(&oki2_rom, 0, &mut oki2_window);
            }
        }

        let z80 = if cfg.z80_clock > 0 { Some(Z80Cpu::new()) } else { None };
        let z80_ram_len = if cfg.board == BoardKind::Sngkace { 0x800 } else { 0x200 };
        let tilemap_bank = if cfg.board == BoardKind::Sngkace { [0, 1] } else { [0, 0] };

        let state = PsikyoState {
            cfg,
            main_rom,
            audio_rom,
            adpcma_rom,
            adpcmb_rom,
            ymf_rom,
            oki1_rom,
            oki2_rom,
            spritelut,
            sprites_gfx,
            sprites_count,
            tiles_gfx,
            tiles_count,
            main_ram: vec![0; 0x20000],
            spriteram: vec![0; 0x800],
            spriteram_buf: vec![0; 0x800],
            bootleg_sprbuf: vec![0; 0x1000],
            palette_ram: vec![0; 4096],
            palette_rgba: vec![[0, 0, 0, 0xFF]; 4096],
            vram: [vec![0; 4096], vec![0; 4096]],
            vregs: vec![0; 0x1000],
            z80_ram: vec![0; z80_ram_len],
            tilemap_bank,
            sprite_ctrl: 0,
            buffered_sprites: Vec::with_capacity(1024),
            vblank: false,
            pending_irq: 0,
            sound_chip,
            sound_bank: 0,
            soundlatch: 0,
            soundlatch_pending: false,
            sound_nmi_edge: false,
            oki_bank: [0, 0],
            oki1_window,
            oki2_window,
            mcu_direction: 0,
            mcu_inlatch: 0xFF,
            mcu_latch1: 0xFF,
            mcu_latch2: 0xFF,
            mcu_latching: 0x05,
            mcu_control: 0xFF,
            mcu_index: 0,
            mcu_mode: 0,
            mcu_bctrl: 0,
            mcu_status: false,
            input: FrameInput::default(),
            config: DriverConfig::default(),
        };

        let mut driver = Self {
            desc,
            main_cpu: M68020Cpu::new(M68020Model::Mc68ec020),
            z80,
            state,
            fb: vec![0; SCREEN_W * SCREEN_H * 4],
            prio_buf: vec![0; SCREEN_W * SCREEN_H],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            raw_audio: Vec::with_capacity(2048),
            audio_accum: 0.0,
        };
        driver.reset();
        Ok(driver)
    }

    fn step_audio_samples(&mut self, count: usize, render_audio: bool) {
        let out_rate = f64::from(DEFAULT_SAMPLE_RATE);
        match &mut self.state.sound_chip {
            PsikyoSoundChip::Ym2610(ym) => {
                let ratio = YM2610_SAMPLE_RATE / out_rate;
                for _ in 0..count {
                    self.audio_accum += ratio;
                    let mut acc_l = 0i32;
                    let mut acc_r = 0i32;
                    let mut n = 0i32;
                    while self.audio_accum >= 1.0 {
                        self.audio_accum -= 1.0;
                        let (l, r) = ym.step_sample(&self.state.adpcma_rom, &self.state.adpcmb_rom);
                        acc_l += i32::from(l);
                        acc_r += i32::from(r);
                        n += 1;
                    }
                    if render_audio {
                        let (sl, sr) =
                            if n > 0 { ((acc_l / n) as i16, (acc_r / n) as i16) } else { (0, 0) };
                        self.raw_audio.push(sl);
                        self.raw_audio.push(sr);
                    }
                }
            }
            PsikyoSoundChip::Ymf278b(ymf) => {
                let ratio = YMF278B_PCM_RATE / out_rate;
                for _ in 0..count {
                    self.audio_accum += ratio;
                    let mut last = (0i16, 0i16);
                    while self.audio_accum >= 1.0 {
                        self.audio_accum -= 1.0;
                        last = ymf.step_sample(&self.state.ymf_rom);
                    }
                    if render_audio {
                        self.raw_audio.push(last.0);
                        self.raw_audio.push(last.1);
                    }
                }
            }
            PsikyoSoundChip::BootlegOki { oki1, oki2 } => {
                let oki_rate = OKI_CLOCK_HZ / f64::from(oki1.clocks_per_sample());
                let ratio = oki_rate / out_rate;
                for _ in 0..count {
                    self.audio_accum += ratio;
                    let mut s1 = 0i32;
                    let mut s2 = 0i32;
                    while self.audio_accum >= 1.0 {
                        self.audio_accum -= 1.0;
                        s1 = i32::from(oki1.step_sample(&self.state.oki1_window));
                        if let Some(o2) = oki2 {
                            s2 = i32::from(o2.step_sample(&self.state.oki2_window));
                        }
                    }
                    if render_audio {
                        let clamped = ((s1 + s2) >> 1) as i16;
                        self.raw_audio.push(clamped);
                        self.raw_audio.push(clamped);
                    }
                }
            }
        }
    }
}

impl ArcadeDriver for PsikyoDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        let snd = match self.state.cfg.board {
            BoardKind::Sngkace => "Z80 @ 4 MHz + YM2610 @ 8 MHz",
            BoardKind::Gunbird | BoardKind::Btlkroad | BoardKind::S1945n => {
                "Z80 @ 8 MHz + YM2610 @ 8 MHz"
            }
            BoardKind::S1945Sh404 => "Z80 @ 8 MHz + YMF278B (OPL4) @ 33.87 MHz",
            BoardKind::S1945Bl => "1x OKI6295 @ 1 MHz",
            BoardKind::TengaiBl => "2x OKI6295 @ 1 MHz",
        };
        format!(
            "MC68EC020 @ {:.2} MHz, {snd}, Psikyo dual tilemap + zoomed sprites",
            (self.state.cfg.main_clock as f64) / 1_000_000.0
        )
    }

    fn reset(&mut self) {
        self.state.main_ram.fill(0);
        self.state.spriteram.fill(0);
        self.state.spriteram_buf.fill(0);
        self.state.bootleg_sprbuf.fill(0);
        self.state.palette_ram.fill(0);
        self.state.palette_rgba.fill([0, 0, 0, 0xFF]);
        self.state.vram[0].fill(0);
        self.state.vram[1].fill(0);
        self.state.vregs.fill(0);
        self.state.z80_ram.fill(0);
        self.state.tilemap_bank =
            if self.state.cfg.board == BoardKind::Sngkace { [0, 1] } else { [0, 0] };
        self.state.sprite_ctrl = 0;
        self.state.buffered_sprites.clear();
        self.state.vblank = false;
        self.state.pending_irq = 0;
        self.state.sound_bank = 0;
        self.state.soundlatch = 0;
        self.state.soundlatch_pending = false;
        self.state.sound_nmi_edge = false;
        self.state.oki_bank = [0, 0];
        if matches!(self.state.cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) {
            PsikyoState::rebuild_oki_window(&self.state.oki1_rom, 0, &mut self.state.oki1_window);
            if self.state.cfg.board == BoardKind::TengaiBl {
                PsikyoState::rebuild_oki_window(
                    &self.state.oki2_rom,
                    0,
                    &mut self.state.oki2_window,
                );
            }
        }
        self.state.mcu_direction = 0;
        self.state.mcu_inlatch = 0xFF;
        self.state.mcu_latch1 = 0xFF;
        self.state.mcu_latch2 = 0xFF;
        self.state.mcu_latching = 0x05;
        self.state.mcu_control = 0xFF;
        self.state.mcu_index = 0;
        self.state.mcu_mode = 0;
        self.state.mcu_bctrl = 0;
        self.state.mcu_status = false;

        match &mut self.state.sound_chip {
            PsikyoSoundChip::Ym2610(ym) => ym.reset(),
            PsikyoSoundChip::Ymf278b(ymf) => ymf.reset(),
            PsikyoSoundChip::BootlegOki { oki1, oki2 } => {
                oki1.reset();
                if let Some(o2) = oki2 {
                    o2.reset();
                }
            }
        }

        let mut bus = PsikyoMainBus { st: &mut self.state };
        self.main_cpu.reset(&mut bus);
        if let Some(z80) = &mut self.z80 {
            z80.reset();
        }
        self.mixer.reset();
        self.raw_audio.clear();
        self.audio_accum = 0.0;
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.state.input = *input;
        let refresh = self.desc.screen.refresh_hz.max(1.0);
        let total_samples = ((f64::from(DEFAULT_SAMPLE_RATE)) / refresh).round() as usize;
        self.raw_audio.clear();

        let pct = u64::from(self.state.config.cpu_speed_percent.clamp(25, 400));
        let eff_main_clock = (self.state.cfg.main_clock * pct) / 100;
        let main_cycles_frame = ((eff_main_clock as f64) / refresh).round() as u64;
        let z80_cycles_frame = ((self.state.cfg.z80_clock as f64) / refresh).round() as u64;

        // Slice frame into 64 chunks (~260 us) so Z80 NMI soundlatch handshakes and
        // audio timers synchronize promptly without stalling the 68EC020 across VBlank.
        const SLICES: usize = 64;
        let vblank_slice = (VBLANK_START_LINE * SLICES) / TOTAL_LINES;
        let mut samples_done = 0usize;

        for slice in 0..SLICES {
            let entering_vblank = slice == vblank_slice;
            self.state.vblank = slice >= vblank_slice;
            if entering_vblank {
                self.state.capture_sprites();
                self.state.spriteram_buf.copy_from_slice(&self.state.spriteram);
                self.state.pending_irq = self.state.cfg.vblank_irq;
                self.main_cpu.invalidate_irq_cache();
            }

            let main_delta = main_cycles_frame / SLICES as u64;
            let main_target = self.main_cpu.cycles().wrapping_add(main_delta);
            {
                let mut bus = PsikyoMainBus { st: &mut self.state };
                self.main_cpu.run(&mut bus, main_target);
            }

            if let Some(z80) = &mut self.z80 {
                let z80_delta = z80_cycles_frame / SLICES as u64;
                let z80_target = z80.cycles().wrapping_add(z80_delta);
                let mut zbus = PsikyoZ80Bus { st: &mut self.state };
                z80.run(&mut zbus, z80_target);
            }

            let target_samples = ((slice + 1) * total_samples) / SLICES;
            let chunk = target_samples.saturating_sub(samples_done);
            self.step_audio_samples(chunk, render_audio);
            samples_done = target_samples;
        }

        if render_audio {
            self.mixer.begin_frame(total_samples);
            // MAME's `psikyo.cpp`: everything to one speaker, Gunbird's YM2610 at 0.55.
            let gain = match self.state.sound_chip {
                PsikyoSoundChip::Ym2610(_) if self.state.cfg.board == BoardKind::Sngkace => {
                    route(1.0, 1.0)
                }
                PsikyoSoundChip::Ym2610(_) => route(0.55, 1.0),
                PsikyoSoundChip::Ymf278b(_) => route(1.0, YMF278B_PCM),
                // Both sides are there twice at half size.
                PsikyoSoundChip::BootlegOki { .. } => route(1.0, MSM6295),
            };
            self.mixer.mix_resampled_sum(&self.raw_audio, gain);
            self.mixer.finish_frame(false);
        }

        self.state.vblank = false;
        if render_video {
            self.state.render_frame(&mut self.fb, &mut self.prio_buf);
        }
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame { width: SCREEN_W as u32, height: SCREEN_H as u32, rgba: &self.fb }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.state.config = *config;
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PSIK", 1, |io, _| {
            self.main_cpu.state(io);
            if let Some(z80) = &mut self.z80 {
                z80.state(io);
            }
            io.bytes(&mut self.state.main_ram);
            self.state.spriteram.state(io);
            self.state.spriteram_buf.state(io);
            io.bytes(&mut self.state.bootleg_sprbuf);
            self.state.palette_ram.state(io);
            self.state.vram[0].state(io);
            self.state.vram[1].state(io);
            self.state.vregs.state(io);
            io.bytes(&mut self.state.z80_ram);
            io.bytes(&mut self.state.tilemap_bank);
            self.state.sprite_ctrl.state(io);
            self.state.vblank.state(io);
            self.state.pending_irq.state(io);
            self.state.sound_bank.state(io);
            self.state.soundlatch.state(io);
            self.state.soundlatch_pending.state(io);
            self.state.sound_nmi_edge.state(io);
            io.bytes(&mut self.state.oki_bank);
            self.state.mcu_direction.state(io);
            self.state.mcu_inlatch.state(io);
            self.state.mcu_latch1.state(io);
            self.state.mcu_latch2.state(io);
            self.state.mcu_latching.state(io);
            self.state.mcu_control.state(io);
            self.state.mcu_index.state(io);
            self.state.mcu_mode.state(io);
            self.state.mcu_bctrl.state(io);
            self.state.mcu_status.state(io);
            let mut acc_bits = self.audio_accum.to_bits();
            acc_bits.state(io);
            if io.loading() {
                self.audio_accum = f64::from_bits(acc_bits);
            }
            match &mut self.state.sound_chip {
                PsikyoSoundChip::Ym2610(ym) => ym.state(io),
                PsikyoSoundChip::Ymf278b(ymf) => ymf.state(io),
                PsikyoSoundChip::BootlegOki { oki1, oki2 } => {
                    oki1.state(io);
                    if let Some(o2) = oki2 {
                        o2.state(io);
                    }
                }
            }
            if io.loading() {
                self.state.rebuild_palette();
                if matches!(self.state.cfg.board, BoardKind::S1945Bl | BoardKind::TengaiBl) {
                    PsikyoState::rebuild_oki_window(
                        &self.state.oki1_rom,
                        self.state.oki_bank[0],
                        &mut self.state.oki1_window,
                    );
                    if self.state.cfg.board == BoardKind::TengaiBl {
                        PsikyoState::rebuild_oki_window(
                            &self.state.oki2_rom,
                            self.state.oki_bank[1],
                            &mut self.state.oki2_window,
                        );
                    }
                }
                self.state.capture_sprites();
            }
        });
    }
}
