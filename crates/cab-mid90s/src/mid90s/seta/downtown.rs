//! Seta `downtown` hardware family driver (`downtown.cpp`, 11 sets).
//!
//! Covers:
//! - *Thundercade / Twin Formation* (`tndrcade`, `tndrcadej`): M68000 + W65C02 + X1-001 + YM2203 + YM3812
//! - *Twin Eagle* (`twineagl`): M68000 + W65C02 + X1-001 + X1-012 + X1-010
//! - *DownTown / Mokugeki* (`downtown`, `downtown2`, `downtownj`, `downtownp`): M68000 + W65C02 + X1-001 + X1-012 + X1-010 + 12-way rotary
//! - *Caliber 50* (`calibr50`): M68000 + W65C02 + X1-001 + X1-012 + X1-010 + uPD4701A Loop24 rotary + raster scroll
//! - *U.S. Classic* (`usclssic`): M68000 + W65C02 + X1-001 + X1-012 (6bpp) + X1-010 + muxed uPD4701A trackball
//! - *Arbalester* (`arbalest`) & *Meta Fox* (`metafox`): M68000 + W65C02 + X1-001 + X1-012 + X1-010
#![forbid(unsafe_code)]

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{DOUBLE, OPL, X1_010, YM2203_FM, YM2203_SSG, half, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_6502::{Bus as Bus6502, Cpu as Cpu6502, Variant as Variant6502};
use forge_m68000::{Bus as Bus68k, Cpu as Cpu68k};
use forge_opl::Opl;
use forge_state::{StateIo, Stateful};
use forge_ym2203::Ym2203;

use super::chips::{
    ClipRect, CoinImpulse, TileSet, TrackballState, Upd4701, X1001, X1001Config, X1010Wrap, X1012,
    decode_seta_16x16_4bpp_split, decode_seta_tilemap_4bpp, decode_seta_tilemap_6bpp,
    interleave_24bit_three_bytes, xrgb555_to_rgba,
};
use super::downtown_roms;
use crate::registry::DriverFactory;
use crate::rotary::{Facing, Rotary};
use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, Region, VideoFrame};

/// The buttons that turn a rotary joystick by a notch: L1 or X, and R1 or Y.
const TURN_BUTTONS: [u16; 2] =
    [ArcadePad::BTN5 | ArcadePad::BTN3, ArcadePad::BTN6 | ArcadePad::BTN4];

/// Where DownTown keeps the way each player faces, in the main RAM.
const DOWNTOWN_FACING: Facing = Facing::new([0xF_EF90, 0xF_EFD0], 0);

/// Where Caliber 50 does: in sixteenths of a turn.
const CALIBR50_FACING: Facing = Facing { ways: 16, ..Facing::new([0x2503, 0x2527], 0) };

/// What Caliber 50's optical encoders count for a sixteenth of a turn.
const CALIBR50_COUNTS: i16 = 4;

/// Driver identifier matching [`downtown_roms::DRIVER_ID`].
pub const DRIVER_ID: &str = downtown_roms::DRIVER_ID;

/// Driver factory registered in the Seta family registry.
pub const DRIVER_FACTORY: DriverFactory = DriverFactory {
    driver_id: DRIVER_ID,
    family_name: "Seta DownTown / Twin Eagle / Caliber 50",
    create: create_driver,
};

/// Hardware board sub-variant inside the `downtown.cpp` family.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Variant {
    Tndrcade,
    TndrcadeJ,
    Twineagl,
    Downtown,
    Usclssic,
    Calibr50,
    Arbalest,
    Metafox,
}

impl Variant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "tndrcade" => Self::Tndrcade,
            "tndrcadej" => Self::TndrcadeJ,
            "twineagl" => Self::Twineagl,
            "usclssic" => Self::Usclssic,
            "calibr50" => Self::Calibr50,
            "arbalest" => Self::Arbalest,
            "metafox" => Self::Metafox,
            _ => Self::Downtown,
        }
    }

    const fn has_tilemap(self) -> bool {
        !matches!(self, Self::Tndrcade | Self::TndrcadeJ)
    }

    const fn is_tndrcade(self) -> bool {
        matches!(self, Self::Tndrcade | Self::TndrcadeJ)
    }

    /// The first line of VBLANK: after the visible area MAME's screen gives each board.
    const fn vblank_line(self) -> usize {
        match self {
            Self::Twineagl | Self::Downtown | Self::Calibr50 | Self::Usclssic => 248,
            Self::Tndrcade | Self::TndrcadeJ | Self::Metafox | Self::Arbalest => 240,
        }
    }

    const fn uses_calibr50_sub(self) -> bool {
        matches!(self, Self::Calibr50 | Self::Usclssic)
    }

    const fn vis_y_bounds(self) -> (usize, usize) {
        match self {
            Self::Tndrcade | Self::TndrcadeJ | Self::Arbalest | Self::Metafox => (16, 239),
            Self::Twineagl | Self::Downtown | Self::Usclssic | Self::Calibr50 => (8, 247),
        }
    }

    fn x1001_config(self) -> X1001Config {
        let (fg_flip, fg_noflip) = match self {
            Self::Tndrcade | Self::TndrcadeJ | Self::Twineagl | Self::Metafox => (0, 0),
            Self::Downtown => (0, 1),
            Self::Usclssic => (2, 1),
            Self::Calibr50 => (2, -1),
            Self::Arbalest => (1, 0),
        };
        X1001Config {
            fg_flipxoffs: fg_flip,
            fg_noflipxoffs: fg_noflip,
            fg_flipyoffs: -0x12,
            fg_noflipyoffs: 0x0E,
            bg_flipxoffs: 0,
            bg_noflipxoffs: 0,
            bg_flipyoffs: 1,
            bg_noflipyoffs: -1,
            colorbase: 0,
            spritelimit: 0x1FF,
            transpen: 0,
        }
    }

    const fn x1012_xoffsets(self) -> [i32; 2] {
        match self {
            Self::Twineagl => [-3, 0],
            Self::Downtown => [0, -1],
            Self::Usclssic => [-1, 0],
            Self::Calibr50 => [-2, -3],
            Self::Metafox => [-19, 16],
            Self::Arbalest => [-1, -2],
            Self::Tndrcade | Self::TndrcadeJ => [0, 0],
        }
    }

    /// Factory default 16-bit DIP switch word (`dsw1 = high byte`, `dsw2 = low byte`).
    const fn default_dsw(self) -> u16 {
        match self {
            Self::Tndrcade => 0xF77F,
            Self::TndrcadeJ => 0xF7FF,
            Self::Twineagl => 0xBFF7,
            Self::Downtown => 0xBFF6,
            Self::Usclssic => 0xFEFF,
            Self::Calibr50 => 0xFDFF,
            Self::Arbalest => 0xFFFF,
            Self::Metafox => 0xF1FF,
        }
    }
}

/// Shared hardware bus state for Seta `downtown` boards (accessed by both 68k and 65C02).
struct DowntownHw {
    variant: Variant,
    main_rom: Vec<u8>,
    sub_rom_mem: Vec<u8>,
    sub_bank_count: usize,
    sub_bank: usize,
    sub_ram: Vec<u8>,
    main_ram: Vec<u8>,
    extra_ram: Vec<u8>,
    nvram: Vec<u8>,
    shared_ram: Vec<u8>,
    paletteram: Vec<u16>,
    usclssic_prom: Vec<u8>,

    spritegen: X1001,
    tiles: X1012,
    x1snd: X1010Wrap,
    ym2203: Ym2203,
    ym3812: Opl,
    upd4701: Upd4701,

    soundlatch: [u8; 2],
    soundlatch0_pending: bool,
    sub_ctrl_data: u8,
    sub_reset_held: bool,
    sub_reset_pulse: bool,
    sub_irq_line: bool,
    sub_nmi_pulse: bool,
    sub_spin_cycles: u32,

    irq_mask: u8,

    // Board-specific protections / latches
    twineagl_xram: [u8; 8],
    twineagl_tilebank: [u8; 4],
    downtown_prot: Vec<u8>,
    usclssic_port_select: bool,
    usclssic_tiles_offset: u16,

    // Live inputs
    in_p1: u8,
    in_p2: u8,
    in_coins: u8,
    in_dsw: u16,
    rotary: [Rotary; 2],
    trackball: [TrackballState; 2],
    usclssic_btns: [u8; 2],

    // Audio sample buffers (native chip rate per frame)
    x1_buf: Vec<i16>,
    ym2203_buf: Vec<i16>,
    ym3812_buf: Vec<i16>,
    audio_frac_x1: u64,
    audio_frac_ym: u64,

    // Caliber 50 raster scroll history per scanline (`vctrl` snapshots)
    current_scanline: usize,
    calibr50_scroll_x: [i32; 256],
    calibr50_scroll_y: [i32; 256],
    calibr50_last_raster_line: usize,
}

impl DowntownHw {
    fn new(variant: Variant, rom_set: &LoadedRomSet) -> Self {
        let main_rom =
            rom_set.region("maincpu").map(<[u8]>::to_vec).unwrap_or_else(|| vec![0; 0x80000]);
        let raw_sub = rom_set.region("sub").unwrap_or(&[]);
        let (sub_rom_mem, sub_bank_count) = build_sub_rom_memory(variant, raw_sub);

        let x1_rom = rom_set.region("x1snd").unwrap_or(&[]);
        let usclssic_prom = rom_set.region("proms").map(<[u8]>::to_vec).unwrap_or_default();

        let main_ram_size = match variant {
            Variant::Tndrcade | Variant::TndrcadeJ => 0x4000,
            Variant::Calibr50 | Variant::Usclssic => 0x10000,
            _ => 0x100000,
        };

        let mut downtown_prot = vec![0xFFu8; 0x100];
        if variant != Variant::Downtown {
            downtown_prot.clear();
        }

        let mut hw = Self {
            variant,
            main_rom,
            sub_rom_mem,
            sub_bank_count,
            sub_bank: 0,
            sub_ram: vec![0; 0x200],
            main_ram: vec![0; main_ram_size],
            extra_ram: vec![0; 0x1000],
            nvram: vec![0; 0x1000],
            shared_ram: vec![0; 0x800],
            paletteram: vec![0; 0x200],
            usclssic_prom,
            spritegen: X1001::new(variant.x1001_config()),
            tiles: X1012::new(variant.x1012_xoffsets()),
            x1snd: X1010Wrap::new(16_000_000, x1_rom),
            ym2203: Ym2203::new(),
            ym3812: Opl::ym3812(),
            upd4701: Upd4701::new(),
            soundlatch: [0; 2],
            soundlatch0_pending: false,
            sub_ctrl_data: 0,
            sub_reset_held: false,
            sub_reset_pulse: false,
            sub_irq_line: false,
            sub_nmi_pulse: false,
            sub_spin_cycles: 0,
            irq_mask: 0,
            twineagl_xram: [0; 8],
            twineagl_tilebank: [0; 4],
            downtown_prot,
            usclssic_port_select: false,
            usclssic_tiles_offset: 0,
            in_p1: 0xFF,
            in_p2: 0xFF,
            in_coins: 0xFF,
            in_dsw: variant.default_dsw(),
            rotary: [Rotary::default(); 2],
            trackball: [TrackballState::default(), TrackballState::default()],
            usclssic_btns: [0xFF; 2],
            x1_buf: Vec::with_capacity(1200),
            ym2203_buf: Vec::with_capacity(1200),
            ym3812_buf: Vec::with_capacity(1200),
            audio_frac_x1: 0,
            audio_frac_ym: 0,
            current_scanline: 0,
            calibr50_scroll_x: [0; 256],
            calibr50_scroll_y: [0; 256],
            calibr50_last_raster_line: 0,
        };
        hw.reset_preserve_nvram();
        hw
    }

    fn reset_preserve_nvram(&mut self) {
        self.sub_bank = 0;
        self.sub_ram.fill(0);
        self.main_ram.fill(0);
        self.extra_ram.fill(0);
        self.shared_ram.fill(0);
        self.paletteram.fill(0);
        self.spritegen.reset();
        self.tiles.reset();
        self.x1snd.reset();
        self.ym2203.reset();
        self.ym3812.reset();
        self.upd4701.reset();
        self.soundlatch = [0; 2];
        self.soundlatch0_pending = false;
        self.sub_ctrl_data = 0;
        self.sub_reset_held = false;
        self.sub_reset_pulse = false;
        self.sub_irq_line = false;
        self.sub_nmi_pulse = false;
        self.sub_spin_cycles = 0;
        self.irq_mask = 0;
        self.twineagl_xram = [0; 8];
        self.twineagl_tilebank = [0; 4];
        self.usclssic_port_select = false;
        self.usclssic_tiles_offset = 0;
        if self.variant.uses_calibr50_sub() {
            self.calibr50_sub_bankswitch_w(0);
        }
    }

    #[inline]
    fn assert_68k_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.irq_mask |= 1 << level;
        }
    }

    #[inline]
    fn clear_68k_irq(&mut self, level: u8) {
        if (1..=7).contains(&level) {
            self.irq_mask &= !(1 << level);
        }
    }

    #[inline]
    fn highest_68k_irq(&self) -> u8 {
        for lvl in (1..=7u8).rev() {
            if (self.irq_mask & (1 << lvl)) != 0 {
                return lvl;
            }
        }
        0
    }

    #[inline]
    fn dsw1_r(&self) -> u8 {
        ((self.in_dsw >> 8) & 0xFF) as u8
    }

    #[inline]
    fn dsw2_r(&self) -> u8 {
        (self.in_dsw & 0xFF) as u8
    }

    fn sub_ctrl_w(&mut self, offset: usize, data: u8) {
        match offset {
            0 => {
                if (self.sub_ctrl_data & 1) == 0 && (data & 1) != 0 {
                    self.sub_reset_pulse = true;
                }
                self.sub_ctrl_data = data;
            }
            2 => {
                self.soundlatch[0] = data;
            }
            3 => {
                self.soundlatch[1] = data;
            }
            _ => {}
        }
    }

    fn sub_bankswitch_w(&mut self, data: u8) {
        let bank = usize::from(data >> 4);
        self.sub_bank = if self.sub_bank_count > 1 { bank % self.sub_bank_count } else { 0 };
    }

    fn sub_bankswitch_lockout_w(&mut self, data: u8) {
        self.sub_bankswitch_w(data);
        self.sub_irq_line = false;
    }

    fn calibr50_sub_bankswitch_w(&mut self, data: u8) {
        self.sub_bankswitch_w(data);
        if (data & 0x08) == 0 {
            self.soundlatch0_pending = false;
        }
        if (data & 0x04) == 0 {
            self.sub_irq_line = false;
        }
        self.x1snd.muted = (data & 0x02) == 0;
    }

    fn flush_calibr50_raster_up_to(&mut self, line: usize) {
        let target = line.min(256);
        let flip = self.spritegen.flip_screen();
        let (vis_min_y, vis_max_y) = self.variant.vis_y_bounds();
        let vis_dimy = (vis_max_y - vis_min_y + 1) as i32;
        self.tiles.update_scroll(vis_dimy, flip);
        let sx = self.tiles.scrollx;
        let sy = self.tiles.scrolly;
        let start = self.calibr50_last_raster_line.min(256);
        for y in start..target {
            self.calibr50_scroll_x[y] = sx;
            self.calibr50_scroll_y[y] = sy;
        }
        self.calibr50_last_raster_line = target;
    }

    fn usclssic_lockout_w(&mut self, data: u8) {
        self.usclssic_tiles_offset = if (data & 0x10) != 0 { 0x4000 } else { 0 };
        let sel = (data & 0x40) != 0;
        if sel != self.usclssic_port_select {
            self.usclssic_port_select = sel;
            self.update_usclssic_switches();
        }
        let rst = (data & 0x80) != 0;
        self.upd4701.resetx_w(rst);
        self.upd4701.resety_w(rst);
    }

    fn update_usclssic_switches(&mut self) {
        let bits = self.usclssic_btns[usize::from(self.usclssic_port_select)];
        // hc157 bit 0 -> middle, bit 1 -> right (BTN1), bit 2 -> left (START)
        self.upd4701.set_switches((bits & 4) != 0, (bits & 2) != 0, (bits & 1) != 0);
    }

    fn downtown_ip_r(&self, offset: usize) -> u8 {
        let [dir1, dir2] = self.rotary.map(|grip| !(0x800u16 >> grip.clockwise()) & 0x0FFF);
        match offset & 7 {
            0 => (self.in_coins & 0xF0) | ((dir1 >> 8) as u8 & 0x0F),
            1 => (dir1 & 0xFF) as u8,
            2 => self.in_p1,
            3 => 0xFF,
            4 => ((dir2 >> 8) & 0x0F) as u8,
            5 => (dir2 & 0xFF) as u8,
            6 => self.in_p2,
            _ => 0xFF,
        }
    }

    fn read_68k_word(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFF_FFFE;
        match self.variant {
            Variant::Tndrcade | Variant::TndrcadeJ => self.read_tndrcade_word(a),
            Variant::Calibr50 => self.read_calibr50_word(a),
            Variant::Usclssic => self.read_usclssic_word(a),
            _ => self.read_downtown_word(a),
        }
    }

    fn write_68k_word(&mut self, addr: u32, data: u16, mask: u16) {
        let a = addr & 0xFF_FFFE;
        match self.variant {
            Variant::Tndrcade | Variant::TndrcadeJ => self.write_tndrcade_word(a, data, mask),
            Variant::Calibr50 => self.write_calibr50_word(a, data, mask),
            Variant::Usclssic => self.write_usclssic_word(a, data, mask),
            _ => self.write_downtown_word(a, data, mask),
        }
    }

    fn read_tndrcade_word(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x380000..=0x3803FE => self.paletteram[((a - 0x380000) >> 1) as usize],
            0x600000..=0x6005FE => self.spritegen.spriteylow_r16(((a - 0x600000) >> 1) as usize),
            0x600600..=0x600606 => self.spritegen.spritectrl_r16(((a - 0x600600) >> 1) as usize),
            0xA00000..=0xA00FFE => {
                let off = ((a - 0xA00000) >> 1) as usize;
                u16::from(self.shared_ram[off & 0x7FF])
            }
            0xC00000..=0xC03FFE => self.spritegen.spritecode_r16(((a - 0xC00000) >> 1) as usize),
            0xE00000..=0xE03FFE => read_be16(&self.main_ram, (a - 0xE00000) as usize),
            0xFFC000..=0xFFFFFE => read_be16(&self.main_ram, (a - 0xFFC000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_tndrcade_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000 => self.clear_68k_irq(2),
            0x380000..=0x3803FE => {
                let idx = ((a - 0x380000) >> 1) as usize;
                self.paletteram[idx] = (self.paletteram[idx] & !mask) | (data & mask);
            }
            0x400000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0x600000..=0x6005FE => {
                self.spritegen.spriteylow_w16(((a - 0x600000) >> 1) as usize, data, mask);
            }
            0x600600..=0x600606 => {
                self.spritegen.spritectrl_w16(((a - 0x600600) >> 1) as usize, data, mask);
            }
            0x800000..=0x800006 => {
                if (mask & 0x00FF) != 0 {
                    self.sub_ctrl_w(((a - 0x800000) >> 1) as usize, (data & 0xFF) as u8);
                }
            }
            0xA00000..=0xA00FFE => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xA00000) >> 1) as usize;
                    self.shared_ram[off & 0x7FF] = (data & 0xFF) as u8;
                }
            }
            0xC00000..=0xC03FFE => {
                self.spritegen.spritecode_w16(((a - 0xC00000) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                write_be16(&mut self.main_ram, (a - 0xE00000) as usize, data, mask)
            }
            0xFFC000..=0xFFFFFE => {
                write_be16(&mut self.main_ram, (a - 0xFFC000) as usize, data, mask)
            }
            _ => {}
        }
    }

    fn read_downtown_word(&mut self, a: u32) -> u16 {
        if self.variant == Variant::Arbalest && (0x080000..=0x08000E).contains(&a) {
            return 0;
        }
        match a {
            0x000000..=0x09FFFE => read_be16(&self.main_rom, a as usize),
            0x100000..=0x103FFE => self.x1snd.word_r(((a - 0x100000) >> 1) as usize),
            0x200000..=0x2001FE => match self.variant {
                Variant::Twineagl if (0x200100..=0x20010E).contains(&a) => {
                    u16::from(self.twineagl_xram[((a - 0x200100) >> 1) as usize])
                }
                Variant::Downtown => {
                    let off = ((a - 0x200000) >> 1) as usize;
                    if self.downtown_prot[0xF8 / 2] == 0xA3 && (0x80..=0x85).contains(&off) {
                        const WORD: &[u8; 6] = b"WALTZ0";
                        return u16::from(WORD[off - 0x80]);
                    }
                    u16::from(self.downtown_prot[off & 0xFF])
                }
                _ => 0,
            },
            0x21C000..=0x21FFFE if self.variant == Variant::Metafox => {
                let off = ((a - 0x21C000) >> 1) as usize;
                match off {
                    0x0000 => 0x3D,
                    0x0800 => 0x76,
                    0x1000 => 0x10,
                    _ => (off.wrapping_mul(0x1F)) as u16,
                }
            }
            0x600000 => u16::from(self.dsw1_r()),
            0x600002 => u16::from(self.dsw2_r()),
            0x700000..=0x7003FE => self.paletteram[((a - 0x700000) >> 1) as usize],
            0x800000..=0x8000FE if self.variant == Variant::Twineagl => 0,
            0x900000..=0x903FFE => self.tiles.vram_r(((a - 0x900000) >> 1) as usize),
            0xB00000..=0xB00FFE => {
                let off = ((a - 0xB00000) >> 1) as usize;
                u16::from(self.shared_ram[off & 0x7FF])
            }
            0xD00000..=0xD005FE => self.spritegen.spriteylow_r16(((a - 0xD00000) >> 1) as usize),
            0xD00600..=0xD00606 => self.spritegen.spritectrl_r16(((a - 0xD00600) >> 1) as usize),
            0xE00000..=0xE03FFE => self.spritegen.spritecode_r16(((a - 0xE00000) >> 1) as usize),
            0xF00000..=0xFFFFFE => read_be16(&self.main_ram, (a - 0xF00000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_downtown_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x100000..=0x103FFE => self.x1snd.word_w(((a - 0x100000) >> 1) as usize, data, mask),
            0x200000..=0x2001FE => match self.variant {
                Variant::Twineagl if (0x200100..=0x20010E).contains(&a) => {
                    if (mask & 0x00FF) != 0 {
                        self.twineagl_xram[((a - 0x200100) >> 1) as usize] = (data & 0xFF) as u8;
                    }
                }
                Variant::Downtown if (mask & 0x00FF) != 0 => {
                    let off = ((a - 0x200000) >> 1) as usize;
                    self.downtown_prot[off & 0xFF] = (data & 0xFF) as u8;
                }
                _ => {}
            },
            0x300000 => self.clear_68k_irq(2),
            0x400000..=0x400006 => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0x400000) >> 1) as usize;
                    self.twineagl_tilebank[off & 3] = (data & 0xFF) as u8;
                }
            }
            0x500000 => {
                if (mask & 0x00FF) != 0 && ((data & 0x30) == 0) {
                    self.clear_68k_irq(1);
                    self.clear_68k_irq(3);
                }
            }
            0x700000..=0x7003FE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.paletteram[idx] = (self.paletteram[idx] & !mask) | (data & mask);
            }
            0x800000..=0x800004 => {
                self.tiles.vctrl_w(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x900000..=0x903FFE => {
                self.tiles.vram_w(((a - 0x900000) >> 1) as usize, data, mask);
            }
            0xA00000..=0xA00006 => {
                if (mask & 0x00FF) != 0 {
                    self.sub_ctrl_w(((a - 0xA00000) >> 1) as usize, (data & 0xFF) as u8);
                }
            }
            0xB00000..=0xB00FFE => {
                if (mask & 0x00FF) != 0 {
                    let off = ((a - 0xB00000) >> 1) as usize;
                    self.shared_ram[off & 0x7FF] = (data & 0xFF) as u8;
                }
            }
            0xC00000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0xD00000..=0xD005FE => {
                self.spritegen.spriteylow_w16(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            0xD00600..=0xD00606 => {
                self.spritegen.spritectrl_w16(((a - 0xD00600) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                self.spritegen.spritecode_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            0xF00000..=0xFFFFFE => {
                write_be16(&mut self.main_ram, (a - 0xF00000) as usize, data, mask)
            }
            _ => {}
        }
    }

    fn read_calibr50_word(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x09FFFE => read_be16(&self.main_rom, a as usize),
            0x100000 => {
                self.clear_68k_irq(4);
                0
            }
            0x200000..=0x200FFE => read_be16(&self.nvram, (a - 0x200000) as usize),
            0x300000 => {
                self.clear_68k_irq(2);
                0
            }
            0x400000 => 0, // watchdog
            0x600000 => u16::from(self.dsw1_r()),
            0x600002 => u16::from(self.dsw2_r()),
            0x700000..=0x7003FE => self.paletteram[((a - 0x700000) >> 1) as usize],
            0x900000..=0x903FFE => self.tiles.vram_r(((a - 0x900000) >> 1) as usize),
            0x904000..=0x904FFE => read_be16(&self.extra_ram, (a - 0x904000) as usize),
            0xA00000 => 0xFF00 | u16::from(self.in_p1),
            0xA00002 => 0xFF00 | u16::from(self.in_p2),
            0xA00008 => 0xFF00 | u16::from(self.in_coins),
            0xA00010..=0xA00016 => u16::from(self.upd4701.read_xy(((a - 0xA00010) >> 1) as usize)),
            0xA00018 => {
                self.upd4701.reset_xy();
                0xFFFF
            }
            0xB00000 => u16::from(self.soundlatch[1]),
            0xD00000..=0xD005FE => self.spritegen.spriteylow_r16(((a - 0xD00000) >> 1) as usize),
            0xD00600..=0xD00606 => self.spritegen.spritectrl_r16(((a - 0xD00600) >> 1) as usize),
            0xE00000..=0xE03FFE => self.spritegen.spritecode_r16(((a - 0xE00000) >> 1) as usize),
            0xFF0000..=0xFFFFFE => read_be16(&self.main_ram, (a - 0xFF0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_calibr50_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x200000..=0x200FFE => write_be16(&mut self.nvram, (a - 0x200000) as usize, data, mask),
            0x300000 => self.clear_68k_irq(2),
            0x500000 => {
                if (mask & 0x00FF) != 0 {
                    let held = (data & 0x10) == 0;
                    if self.sub_reset_held && !held {
                        self.sub_reset_pulse = true;
                    }
                    self.sub_reset_held = held;
                }
            }
            0x700000..=0x7003FE => {
                let idx = ((a - 0x700000) >> 1) as usize;
                self.paletteram[idx] = (self.paletteram[idx] & !mask) | (data & mask);
            }
            0x800000..=0x800004 => {
                self.flush_calibr50_raster_up_to(self.current_scanline);
                self.tiles.vctrl_w(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x900000..=0x903FFE => {
                self.tiles.vram_w(((a - 0x900000) >> 1) as usize, data, mask);
            }
            0x904000..=0x904FFE => {
                write_be16(&mut self.extra_ram, (a - 0x904000) as usize, data, mask)
            }
            0xB00000 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[0] = (data & 0xFF) as u8;
                    self.soundlatch0_pending = true;
                }
            }
            0xC00000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0xD00000..=0xD005FE => {
                self.spritegen.spriteylow_w16(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            0xD00600..=0xD00606 => {
                self.spritegen.spritectrl_w16(((a - 0xD00600) >> 1) as usize, data, mask);
            }
            0xE00000..=0xE03FFE => {
                self.spritegen.spritecode_w16(((a - 0xE00000) >> 1) as usize, data, mask);
            }
            0xFF0000..=0xFFFFFE => {
                write_be16(&mut self.main_ram, (a - 0xFF0000) as usize, data, mask)
            }
            _ => {}
        }
    }

    fn read_usclssic_word(&mut self, a: u32) -> u16 {
        match a {
            0x000000..=0x07FFFE => read_be16(&self.main_rom, a as usize),
            0x800000..=0x8005FE => self.spritegen.spriteylow_r16(((a - 0x800000) >> 1) as usize),
            0x800600..=0x800606 => self.spritegen.spritectrl_r16(((a - 0x800600) >> 1) as usize),
            0xA00000..=0xA00004 => self.tiles.vctrl_r(((a - 0xA00000) >> 1) as usize),
            0xB00000..=0xB003FE => self.paletteram[((a - 0xB00000) >> 1) as usize],
            0xB40000..=0xB40006 => u16::from(self.upd4701.read_xy(((a - 0xB40000) >> 1) as usize)),
            0xB40010 => u16::from(self.in_coins),
            0xB40018..=0xB4001E => {
                let off = ((a - 0xB40018) >> 1) as usize;
                match off {
                    0 => (self.in_dsw >> 8) & 0x0F,
                    1 => (self.in_dsw >> 12) & 0x0F,
                    2 => self.in_dsw & 0x0F,
                    _ => (self.in_dsw >> 4) & 0x0F,
                }
            }
            0xB80000 => {
                self.clear_68k_irq(4);
                0
            }
            0xC00000..=0xC03FFE => self.spritegen.spritecode_r16(((a - 0xC00000) >> 1) as usize),
            0xD00000..=0xD03FFE => self.tiles.vram_r(((a - 0xD00000) >> 1) as usize),
            0xD04000..=0xD04FFE => read_be16(&self.extra_ram, (a - 0xD04000) as usize),
            0xE00000..=0xE00FFE => read_be16(&self.nvram, (a - 0xE00000) as usize),
            0xFF0000..=0xFFFFFE => read_be16(&self.main_ram, (a - 0xFF0000) as usize),
            _ => 0xFFFF,
        }
    }

    fn write_usclssic_word(&mut self, a: u32, data: u16, mask: u16) {
        match a {
            0x800000..=0x8005FE => {
                self.spritegen.spriteylow_w16(((a - 0x800000) >> 1) as usize, data, mask);
            }
            0x800600..=0x800606 => {
                self.spritegen.spritectrl_w16(((a - 0x800600) >> 1) as usize, data, mask);
            }
            0x900000 => {
                if (mask & 0xFF00) != 0 {
                    self.spritegen.spritebgflag_w8((data >> 8) as u8);
                }
            }
            0xA00000..=0xA00004 => {
                self.tiles.vctrl_w(((a - 0xA00000) >> 1) as usize, data, mask);
            }
            0xB00000..=0xB003FE => {
                let idx = ((a - 0xB00000) >> 1) as usize;
                self.paletteram[idx] = (self.paletteram[idx] & !mask) | (data & mask);
            }
            0xB40000 => {
                if (mask & 0x00FF) != 0 {
                    self.usclssic_lockout_w((data & 0xFF) as u8);
                }
            }
            0xB4000A => self.clear_68k_irq(2),
            0xB40010 => {
                if (mask & 0x00FF) != 0 {
                    self.soundlatch[0] = (data & 0xFF) as u8;
                    self.soundlatch0_pending = true;
                }
            }
            0xC00000..=0xC03FFE => {
                self.spritegen.spritecode_w16(((a - 0xC00000) >> 1) as usize, data, mask);
            }
            0xD00000..=0xD03FFE => {
                self.tiles.vram_w(((a - 0xD00000) >> 1) as usize, data, mask);
            }
            0xD04000..=0xD04FFE => {
                write_be16(&mut self.extra_ram, (a - 0xD04000) as usize, data, mask)
            }
            0xE00000..=0xE00FFE => write_be16(&mut self.nvram, (a - 0xE00000) as usize, data, mask),
            0xFF0000..=0xFFFFFE => {
                write_be16(&mut self.main_ram, (a - 0xFF0000) as usize, data, mask)
            }
            _ => {}
        }
    }

    fn read_sub_byte(&mut self, addr: u16) -> u8 {
        if self.variant.uses_calibr50_sub() {
            return match addr {
                0x0000..=0x1FFF => self.x1snd.byte_r(usize::from(addr ^ 0x1000)),
                0x4000 => self.soundlatch[0],
                0x8000..=0xBFFF => {
                    let off = 0xC000 + self.sub_bank * 0x4000 + usize::from(addr - 0x8000);
                    self.sub_rom_mem[off % self.sub_rom_mem.len()]
                }
                0xC000..=0xFFFF => self.sub_rom_mem[usize::from(addr) % self.sub_rom_mem.len()],
                _ => 0xFF,
            };
        }

        match addr {
            0x0000..=0x01FF => self.sub_ram[usize::from(addr)],
            0x0800 => {
                if self.variant.is_tndrcade() {
                    0xFF
                } else {
                    self.soundlatch[0]
                }
            }
            0x0801 => {
                if self.variant.is_tndrcade() {
                    0xFF
                } else {
                    self.soundlatch[1]
                }
            }
            0x1000..=0x1007 => match self.variant {
                Variant::Downtown => self.downtown_ip_r(usize::from(addr - 0x1000)),
                Variant::Metafox | Variant::Arbalest => match addr {
                    0x1000 => self.in_coins,
                    0x1002 => self.in_p1,
                    // Read at boot and expected 0; nothing drives it (MAME `metafox_sub_map`).
                    0x1004 => 0x00,
                    0x1006 => self.in_p2,
                    _ => 0xFF,
                },
                _ => match addr {
                    0x1000 => self.in_p1,
                    0x1001 => self.in_p2,
                    0x1002 => self.in_coins,
                    _ => 0xFF,
                },
            },
            0x2000..=0x2001 if self.variant.is_tndrcade() => {
                self.ym2203.set_port_a(self.dsw1_r());
                self.ym2203.set_port_b(self.dsw2_r());
                self.ym2203.read_port((addr & 1) as u8)
            }
            0x5000..=0x57FF => self.shared_ram[usize::from(addr - 0x5000)],
            0x6000..=0x7FFF => self.sub_rom_mem[usize::from(addr) % self.sub_rom_mem.len()],
            0x8000..=0xBFFF => {
                let off = 0xC000 + self.sub_bank * 0x4000 + usize::from(addr - 0x8000);
                self.sub_rom_mem[off % self.sub_rom_mem.len()]
            }
            0xC000..=0xFFFF => self.sub_rom_mem[usize::from(addr) % self.sub_rom_mem.len()],
            _ => 0xFF,
        }
    }

    fn write_sub_byte(&mut self, addr: u16, val: u8) {
        if self.variant.uses_calibr50_sub() {
            match addr {
                0x0000..=0x1FFF => self.x1snd.byte_w(usize::from(addr ^ 0x1000), val),
                0x4000 => self.calibr50_sub_bankswitch_w(val),
                0xC000 => {
                    self.soundlatch[1] = val;
                    // MAME calibr50_soundlatch2_w: spin 65C02 50 usec (~100 cycles @ 2 MHz)
                    self.sub_spin_cycles = 100;
                }
                _ => {}
            }
            return;
        }

        match addr {
            0x0000..=0x01FF => self.sub_ram[usize::from(addr)] = val,
            0x1000 => self.sub_bankswitch_lockout_w(val),
            0x2000..=0x2001 if self.variant.is_tndrcade() => {
                self.ym2203.write_port((addr & 1) as u8, val);
            }
            0x3000..=0x3001 if self.variant.is_tndrcade() => {
                self.ym3812.write_port((addr & 1) as u8, val);
            }
            0x5000..=0x57FF => self.shared_ram[usize::from(addr - 0x5000)] = val,
            _ => {}
        }
    }

    /// Steps native sound chips for `main_cycles` of the 8 MHz 68000 clock.
    fn step_audio(&mut self, main_cycles: u64, render_audio: bool) {
        if self.variant.is_tndrcade() {
            // YM2203 & YM3812 both clocked at 4 MHz -> 4_000_000 / 72 = 55_555.555 Hz
            // Ratio: 4_000_000 / 72 vs 8_000_000 -> 1 sample every 144 main cycles!
            self.audio_frac_ym += main_cycles;
            let samples = self.audio_frac_ym / 144;
            self.audio_frac_ym %= 144;
            if render_audio {
                for _ in 0..samples {
                    self.ym2203_buf.push(half(
                        self.ym2203
                            .step_sample_mixed(route(0.35, YM2203_FM), route(0.35, YM2203_SSG)),
                    ));
                    self.ym3812_buf.push(self.ym3812.step_sample());
                }
            } else if samples > 0 {
                self.ym2203.step_timers_only(samples as u32);
                self.ym3812.step_timers_only(samples as u32);
            }
        } else {
            // X1-010 @ 16 MHz -> 31,250 Hz -> 1 sample every 256 main (8 MHz) cycles!
            self.audio_frac_x1 += main_cycles;
            let samples = self.audio_frac_x1 / 256;
            self.audio_frac_x1 %= 256;
            for _ in 0..samples {
                let (l, r) = self.x1snd.step_sample();
                if render_audio {
                    self.x1_buf.push(l);
                    self.x1_buf.push(r);
                }
            }
        }
    }
}

impl Bus68k for DowntownHw {
    fn read_byte(&mut self, addr: u32, _at: u64) -> u8 {
        let w = self.read_68k_word(addr & !1);
        if (addr & 1) == 0 { (w >> 8) as u8 } else { (w & 0xFF) as u8 }
    }

    fn read_word(&mut self, addr: u32, _at: u64) -> u16 {
        self.read_68k_word(addr)
    }

    fn write_byte(&mut self, addr: u32, val: u8, _at: u64) {
        if (addr & 1) == 0 {
            self.write_68k_word(addr & !1, u16::from(val) << 8, 0xFF00);
        } else {
            self.write_68k_word(addr & !1, u16::from(val), 0x00FF);
        }
    }

    fn write_word(&mut self, addr: u32, val: u16, _at: u64) {
        self.write_68k_word(addr, val, 0xFFFF);
    }

    fn ipl(&mut self, _at: u64) -> u8 {
        self.highest_68k_irq()
    }
}

impl Bus6502 for DowntownHw {
    fn read(&mut self, address: u16) -> u8 {
        self.read_sub_byte(address)
    }

    fn write(&mut self, address: u16, value: u8) {
        self.write_sub_byte(address, value);
    }

    fn nmi(&mut self) -> bool {
        if self.variant.uses_calibr50_sub() { self.soundlatch0_pending } else { self.sub_nmi_pulse }
    }

    fn irq(&mut self) -> bool {
        self.sub_irq_line
    }
}

impl Stateful for DowntownHw {
    fn state(&mut self, io: &mut StateIo) {
        self.sub_bank.state(io);
        self.sub_ram.state(io);
        self.main_ram.state(io);
        self.extra_ram.state(io);
        self.nvram.state(io);
        self.shared_ram.state(io);
        self.paletteram.state(io);
        self.spritegen.state(io);
        self.tiles.state(io);
        self.x1snd.state(io);
        self.ym2203.state(io);
        self.ym3812.state(io);
        self.upd4701.state(io);
        self.soundlatch.state(io);
        self.soundlatch0_pending.state(io);
        self.sub_ctrl_data.state(io);
        self.sub_reset_held.state(io);
        self.sub_reset_pulse.state(io);
        self.sub_irq_line.state(io);
        self.sub_nmi_pulse.state(io);
        self.sub_spin_cycles.state(io);
        self.irq_mask.state(io);
        self.twineagl_xram.state(io);
        self.twineagl_tilebank.state(io);
        self.downtown_prot.state(io);
        self.usclssic_port_select.state(io);
        self.usclssic_tiles_offset.state(io);
        // Twelve bytes, with each grip's notch where it has always been.
        for grip in &mut self.rotary {
            grip.grip_state(io);
        }
        for grip in &mut self.rotary {
            grip.answer_state(io);
        }
        [0u8; 2].state(io);
        self.trackball[0].state(io);
        self.trackball[1].state(io);
        self.audio_frac_x1.state(io);
        self.audio_frac_ym.state(io);
    }
}

/// Complete Seta `downtown` family arcade board driver.
pub struct DowntownDriver {
    rom_set: &'static RomSetDesc,
    config: DriverConfig,
    maincpu: Cpu68k,
    subcpu: Cpu6502,
    hw: DowntownHw,
    sprites_gfx: TileSet,
    tiles_gfx: TileSet,
    tiles_gfx1: Option<TileSet>,
    coins: CoinImpulse,
    mixer: AudioMixer,
    audio_frac_out: u64,
    indexed_fb: Vec<u16>,
    palette_rgba: Vec<[u8; 4]>,
    rgba_fb: Vec<u8>,
}

impl DowntownDriver {
    fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Self {
        let variant = Variant::from_shortname(rom_set.desc.shortname);
        let hw = DowntownHw::new(variant, rom_set);

        let sprites_rom = rom_set.region("sprites").unwrap_or(&[]);
        let sprites_gfx = decode_seta_16x16_4bpp_split(sprites_rom, 32, 0);

        let (tiles_gfx, tiles_gfx1) = if variant == Variant::Usclssic {
            let p0 = rom_set.region("tiles_p0").unwrap_or(&[]);
            let p1 = rom_set.region("tiles_p1").unwrap_or(&[]);
            let p2 = rom_set.region("tiles_p2").unwrap_or(&[]);
            let interleaved = interleave_24bit_three_bytes(p0, p1, p2);
            let g0 = decode_seta_tilemap_6bpp(&interleaved, 32, 512);
            let g1 = decode_seta_tilemap_6bpp(&interleaved, 32, 512 + 64 * 32);
            (g0, Some(g1))
        } else if variant.has_tilemap() {
            let tiles_rom = rom_set.region("tiles").unwrap_or(&[]);
            (decode_seta_tilemap_4bpp(tiles_rom, 32, 0), None)
        } else {
            (TileSet::empty(16, 16, 16, 32), None)
        };

        let pal_len = if variant == Variant::Usclssic { 512 + 64 * 32 * 2 } else { 512 };

        let w = rom_set.desc.screen.width as usize;
        let h = rom_set.desc.screen.height as usize;

        let mut drv = Self {
            rom_set: rom_set.desc,
            config: *config,
            maincpu: Cpu68k::new(),
            subcpu: Cpu6502::new(Variant6502::Cmos65sc02),
            hw,
            sprites_gfx,
            tiles_gfx,
            tiles_gfx1,
            coins: CoinImpulse::default(),
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac_out: 0,
            indexed_fb: vec![0; 512 * 256],
            palette_rgba: vec![[0, 0, 0, 0xFF]; pal_len],
            rgba_fb: vec![0; w * h * 4],
        };
        drv.apply_config(config);
        drv.reset();
        drv
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        self.coins.update(
            [
                input.pads[0].has(ArcadePad::COIN),
                input.pads[1].has(ArcadePad::COIN),
                input.service_active || input.pads[0].has(ArcadePad::SERVICE),
                false,
            ],
            5,
        );

        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let v = self.hw.variant;

        if v == Variant::Usclssic {
            let (dx0, dy0) = self.hw.trackball[0].sample_delta(input, 0, 12);
            let (dx1, dy1) = self.hw.trackball[1].sample_delta(input, 1, 12);
            if !self.hw.usclssic_port_select {
                self.hw.upd4701.x_add(dx0);
                self.hw.upd4701.y_add(dy0);
            } else {
                self.hw.upd4701.x_add(dx1);
                self.hw.upd4701.y_add(dy1);
            }
            let b0 = !(if p1.has(ArcadePad::BTN1) || input.pointer.left { 2u8 } else { 0u8 })
                & !(if p1.has(ArcadePad::START) { 4u8 } else { 0u8 });
            let b1 = !(if p2.has(ArcadePad::BTN1) { 2u8 } else { 0u8 })
                & !(if p2.has(ArcadePad::START) { 4u8 } else { 0u8 });
            self.hw.usclssic_btns = [b0, b1];
            self.hw.update_usclssic_switches();
            // Active-high coins on bits 4..7, low bits 0..3 = 0x0F
            let mut c = 0x0Fu8;
            if self.coins.active(0) {
                c |= 0x10;
            }
            if self.coins.active(1) {
                c |= 0x20;
            }
            if self.coins.active(2) {
                c |= 0x40;
            }
            self.hw.in_coins = c;
            return;
        }

        // Common type 1 (tndrcade, twineagl): L=0, R=1, U=2, D=3, B1=4, B2=5, START=7
        // Common type 2 (downtown, calibr50, arbalest, metafox): U=0, D=1, L=2, R=3, B1=4, B2=5, START=7
        let pack_pad = |pad: ArcadePad, type1: bool| -> u8 {
            let mut b = 0xFFu8;
            if type1 {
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
            } else {
                if pad.has(ArcadePad::UP) {
                    b &= !0x01;
                }
                if pad.has(ArcadePad::DOWN) {
                    b &= !0x02;
                }
                if pad.has(ArcadePad::LEFT) {
                    b &= !0x04;
                }
                if pad.has(ArcadePad::RIGHT) {
                    b &= !0x08;
                }
            }
            if pad.has(ArcadePad::BTN1) {
                b &= !0x10;
            }
            if pad.has(ArcadePad::BTN2) {
                b &= !0x20;
            }
            if pad.has(ArcadePad::START) {
                b &= !0x80;
            }
            b
        };

        let is_type1 = matches!(v, Variant::Tndrcade | Variant::TndrcadeJ | Variant::Twineagl);
        self.hw.in_p1 = pack_pad(p1, is_type1);
        self.hw.in_p2 = pack_pad(p2, is_type1);

        let mut c = 0xFFu8;
        if is_type1 {
            if self.coins.active(0) {
                c &= !0x01;
            }
            if self.coins.active(1) {
                c &= !0x02;
            }
            if p1.has(ArcadePad::START) {
                c &= !0x04;
            }
            if p2.has(ArcadePad::START) {
                c &= !0x08;
            }
            if self.coins.active(2) {
                c &= !0x10;
            }
        } else {
            if self.coins.active(2) {
                c &= !0x20;
            }
            if self.coins.active(1) {
                c &= !0x40;
            }
            if self.coins.active(0) {
                c &= !0x80;
            }
        }
        self.hw.in_coins = c;

        // Rotary controls
        if v == Variant::Downtown {
            for p in 0..2 {
                let facing = DOWNTOWN_FACING.in_bytes(&self.hw.main_ram, p);
                self.hw.rotary[p].turn(input, p, TURN_BUTTONS, 8, facing);
            }
        } else if v == Variant::Calibr50 {
            let [d1, d2] = [0, 1].map(|p| {
                let facing = CALIBR50_FACING.in_bytes(&self.hw.main_ram, p);
                let step = self.hw.rotary[p].turn(input, p, TURN_BUTTONS, 16, facing);
                i16::from(step) * CALIBR50_COUNTS
            });
            self.hw.upd4701.x_add(d1);
            self.hw.upd4701.y_add(d2);
        }
    }

    fn rebuild_palette(&mut self) {
        if self.hw.variant == Variant::Usclssic {
            // Indirect palette (0x400 indirect entries -> 512 direct + 2x2048 tilemap pens)
            let mut indirect = [[0u8, 0, 0, 0xFF]; 0x400];
            for x in 0..0x200usize {
                let hi = self.hw.usclssic_prom.get(x * 2).copied().unwrap_or(0);
                let lo = self.hw.usclssic_prom.get(x * 2 + 1).copied().unwrap_or(0);
                let c = xrgb555_to_rgba(u16::from_be_bytes([hi, lo]));
                if x >= 0x100 {
                    indirect[x] = c;
                } else {
                    indirect[x + 0x300] = c;
                }
            }
            for i in 0..0x200usize {
                let c = xrgb555_to_rgba(self.hw.paletteram[i]);
                if i >= 0x100 {
                    indirect[i - 0x100] = c;
                } else {
                    indirect[i + 0x200] = c;
                }
            }
            self.palette_rgba[..0x200].copy_from_slice(&indirect[..0x200]);
            for color in 0..0x20usize {
                for pen in 0..0x40usize {
                    let src = 0x200 + ((((color & !3) << 4) + pen) & 0x1FF);
                    self.palette_rgba[0x200 + ((color << 6) | pen)] = indirect[src];
                    self.palette_rgba[0xA00 + ((color << 6) | pen)] = indirect[src];
                }
            }
        } else {
            for i in 0..512usize {
                self.palette_rgba[i] = xrgb555_to_rgba(self.hw.paletteram[i]);
            }
        }
    }

    fn render_frame(&mut self) {
        self.rebuild_palette();

        let v = self.hw.variant;
        let (vis_min_y, vis_max_y) = v.vis_y_bounds();
        let vis_h = vis_max_y - vis_min_y + 1;
        let vis_w = 384usize;
        let clip = ClipRect {
            min_x: 0,
            max_x: (vis_w - 1) as i32,
            min_y: vis_min_y as i32,
            max_y: vis_max_y as i32,
        };

        if !v.has_tilemap() {
            self.indexed_fb.fill(0x1F0);
        } else if v == Variant::Calibr50 {
            let flip = self.hw.spritegen.flip_screen();
            for y in vis_min_y..=vis_max_y {
                self.hw.tiles.scrollx = self.hw.calibr50_scroll_x[y];
                self.hw.tiles.scrolly = self.hw.calibr50_scroll_y[y];
                let line_clip = ClipRect {
                    min_x: 0,
                    max_x: (vis_w - 1) as i32,
                    min_y: y as i32,
                    max_y: y as i32,
                };
                self.hw.tiles.draw(
                    &self.tiles_gfx,
                    self.tiles_gfx1.as_ref(),
                    &mut self.indexed_fb,
                    512,
                    line_clip,
                    flip,
                    true,
                    false,
                    0,
                    |code| code,
                );
            }
        } else {
            let flip = self.hw.spritegen.flip_screen();
            self.hw.tiles.update_scroll(vis_h as i32, flip);
            let tb = self.hw.twineagl_tilebank;
            let us_off = self.hw.usclssic_tiles_offset;
            self.hw.tiles.draw(
                &self.tiles_gfx,
                self.tiles_gfx1.as_ref(),
                &mut self.indexed_fb,
                512,
                clip,
                flip,
                true,
                false,
                0,
                |code| match v {
                    Variant::Usclssic => us_off.wrapping_add(code),
                    Variant::Twineagl
                    | Variant::Downtown
                    | Variant::Metafox
                    | Variant::Arbalest => {
                        if (code & 0x3E00) == 0x3E00 {
                            let idx = usize::from((code & 0x0180) >> 7);
                            (code & 0x007F) | (u16::from(tb[idx] >> 1) << 7)
                        } else {
                            code
                        }
                    }
                    _ => code,
                },
            );
        }

        // X1-001 sprites + column background
        self.hw.spritegen.draw_sprites(
            &self.sprites_gfx,
            &mut self.indexed_fb,
            512,
            256,
            vis_max_y as i32,
            clip,
            0x1000,
            |code, color_hi| {
                let bank = usize::from((color_hi & 0x06) >> 1);
                (code & 0x3FFF) + bank * 0x4000
            },
        );

        // Resolve visible 384 x vis_h window to RGBA8888
        let pal_len = self.palette_rgba.len();
        for y in 0..vis_h {
            let src_row = &self.indexed_fb[(vis_min_y + y) * 512..(vis_min_y + y) * 512 + vis_w];
            let dst_row = &mut self.rgba_fb[y * vis_w * 4..(y + 1) * vis_w * 4];
            for (x, &pen) in src_row.iter().enumerate() {
                let c = self.palette_rgba[(pen as usize) % pal_len];
                let o = x * 4;
                dst_row[o] = c[0];
                dst_row[o + 1] = c[1];
                dst_row[o + 2] = c[2];
                dst_row[o + 3] = c[3];
            }
        }
    }
}

impl ArcadeDriver for DowntownDriver {
    /// DownTown and Caliber 50 have a rotary joystick, which turns with the right stick.
    fn left_stick_is_pad(&self) -> bool {
        matches!(self.rom_set().canonical_parent(), "downtown" | "calibr50")
    }

    fn rom_set(&self) -> &'static RomSetDesc {
        self.rom_set
    }

    fn hardware_summary(&self) -> String {
        if self.hw.variant.is_tndrcade() {
            "M68000 (8 MHz) + W65C02 (2 MHz) | Seta X1-001 | YM2203 + YM3812".to_string()
        } else {
            "M68000 (8 MHz) + W65C02 (2 MHz) | Seta X1-001 + X1-012 | X1-010".to_string()
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        self.hw.x1_buf.clear();
        self.hw.ym2203_buf.clear();
        self.hw.ym3812_buf.clear();
        self.hw.calibr50_last_raster_line = 0;

        let refresh = self.rom_set.screen.refresh_hz;
        let speed = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        const SCANLINES: usize = 256;
        let v = self.hw.variant;
        // Frames on the 68000's clock from VBLANK, as MAME's screen (`crate::frame`); its
        // scanline timers first fire at line 0 after power on.
        let (start, end) = crate::frame::bounds_rate(
            self.maincpu.cycles(),
            8_000_000 * speed / 100,
            (refresh * 10_000.0).round() as u64,
            10_000,
        );
        let frame_cycles = end - (start + 1) as u64;
        let vblank = v.vblank_line();
        let mut prev = start.max(0) as u64;
        for i in 0..SCANLINES {
            let line = (vblank + i) % SCANLINES;
            let main_target = if i + 1 == SCANLINES {
                end
            } else {
                crate::frame::at(start, frame_cycles * (i as u64 + 1) / SCANLINES as u64)
            };
            let line_start = prev;
            let line_end = main_target;
            let line_main = line_end.saturating_sub(line_start);
            prev = line_end;
            let live = start >= 0 || line < vblank;
            self.hw.current_scanline = line;

            // Fire scanline-timed interrupts before stepping the line
            match v {
                _ if !live => {}
                Variant::Tndrcade | Variant::TndrcadeJ => {
                    if line == 240 {
                        self.hw.assert_68k_irq(2);
                        self.hw.sub_nmi_pulse = true;
                    }
                    if line.is_multiple_of(16) {
                        self.hw.sub_irq_line = true;
                    }
                }
                Variant::Twineagl | Variant::Metafox | Variant::Arbalest => {
                    if line == vblank {
                        self.hw.assert_68k_irq(3);
                    }
                    if line == 240 {
                        self.hw.sub_nmi_pulse = true;
                    }
                    if line == 112 {
                        self.hw.sub_irq_line = true;
                    }
                }
                Variant::Downtown => {
                    if line == vblank {
                        self.hw.assert_68k_irq(2);
                    }
                    if line == 240 {
                        self.hw.sub_nmi_pulse = true;
                    }
                    if line == 112 {
                        self.hw.sub_irq_line = true;
                    }
                }
                Variant::Calibr50 => {
                    if line.is_multiple_of(64) {
                        self.hw.assert_68k_irq(4);
                        self.hw.sub_irq_line = true;
                    }
                    if line == 248 {
                        self.hw.assert_68k_irq(2);
                    }
                }
                Variant::Usclssic => {
                    if line.is_multiple_of(64) {
                        self.hw.assert_68k_irq(4);
                    }
                    if line == 240 {
                        self.hw.sub_irq_line = true;
                    }
                    if line == 248 {
                        self.hw.assert_68k_irq(2);
                    }
                }
            }

            if v == Variant::Calibr50 {
                // Fine-grained 68k <-> 65C02 interleave (32 main / 8 sub cycles = 4 usec)
                let mut rem = line_main;
                let mut chunk_end = line_start;
                while rem > 0 {
                    let chunk = rem.min(32);
                    rem -= chunk;
                    chunk_end += chunk;
                    let main_target = chunk_end;
                    crate::trace::run_m68k(&mut self.maincpu, &mut self.hw, main_target, |_| true);
                    if self.hw.sub_reset_pulse {
                        self.hw.sub_reset_pulse = false;
                        self.subcpu.reset();
                        self.hw.sub_spin_cycles = 0;
                    }
                    if !self.hw.sub_reset_held {
                        let sub_chunk = (chunk / 4).max(1);
                        if self.hw.sub_spin_cycles > 0 {
                            let eat = self.hw.sub_spin_cycles.min(sub_chunk as u32);
                            self.hw.sub_spin_cycles -= eat;
                        } else {
                            let sub_target = self.subcpu.cycles() + sub_chunk;
                            while self.subcpu.cycles() < sub_target && self.hw.sub_spin_cycles == 0
                            {
                                self.subcpu.step(&mut self.hw);
                            }
                        }
                    }
                }
            } else {
                crate::trace::run_m68k(&mut self.maincpu, &mut self.hw, line_end, |_| true);

                if self.hw.sub_reset_pulse {
                    self.hw.sub_reset_pulse = false;
                    self.subcpu.reset();
                }
                if !self.hw.sub_reset_held {
                    // Sub 65C02 is 2 MHz = exactly 1/4 of 8 MHz 68000
                    let line_sub = line_main / 4;
                    let sub_target = self.subcpu.cycles() + line_sub;
                    while self.subcpu.cycles() < sub_target {
                        self.subcpu.step(&mut self.hw);
                        // Clear NMI pulse after first instruction sees the rising edge
                        self.hw.sub_nmi_pulse = false;
                    }
                }
                self.hw.sub_nmi_pulse = false;
            }

            self.hw.step_audio(line_main, render_audio);
        }

        if v == Variant::Calibr50 {
            self.hw.flush_calibr50_raster_up_to(256);
        }

        if render_video {
            self.render_frame();
        }

        // End-of-frame sprite buffer copy (X1-001 setac_eof)
        self.hw.spritegen.setac_eof();

        // Mix audio to 44,100 Hz
        let rate_num = u64::from(DEFAULT_SAMPLE_RATE) * 10_000;
        let rate_den = (refresh * 10_000.0).round() as u64;
        self.audio_frac_out += rate_num;
        let out_frames = (self.audio_frac_out / rate_den) as usize;
        self.audio_frac_out %= rate_den;

        self.mixer.begin_frame(out_frames);
        if render_audio {
            if v.is_tndrcade() {
                self.mixer.mix_resampled_mono(&self.hw.ym2203_buf, DOUBLE);
                self.mixer.mix_resampled_mono(&self.hw.ym3812_buf, route(0.50, OPL));
            } else {
                self.mixer.mix_resampled_sum(&self.hw.x1_buf, route(0.50, X1_010));
            }
        }
        let _ = self.mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.hw.reset_preserve_nvram();
        crate::m68k::reset(&mut self.maincpu, &mut self.hw);
        self.subcpu = Cpu6502::new(Variant6502::Cmos65sc02);
        self.subcpu.step(&mut self.hw);
        self.coins = CoinImpulse::default();
        self.mixer.reset();
        self.audio_frac_out = 0;
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            width: self.rom_set.screen.width,
            height: self.rom_set.screen.height,
            rgba: &self.rgba_fb,
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        let mut dsw = self.hw.variant.default_dsw();

        // Apply Free Play on tndrcadej (SW2 bit 7 = 0)
        if self.hw.variant == Variant::TndrcadeJ && config.free_play {
            dsw &= !0x0080;
        }
        // Apply difficulty where standard
        match self.hw.variant {
            Variant::Tndrcade | Variant::TndrcadeJ => {
                if config.difficulty != Difficulty::Default {
                    let bits = match config.difficulty {
                        Difficulty::Easiest | Difficulty::Easy => 0x0002,
                        Difficulty::Normal => 0x0003,
                        Difficulty::Hard => 0x0001,
                        Difficulty::Hardest => 0x0000,
                        Difficulty::Default => 0x0003,
                    };
                    dsw = (dsw & !0x0003) | bits;
                }
            }
            Variant::Downtown | Variant::Calibr50 | Variant::Metafox | Variant::Arbalest
                if config.difficulty != Difficulty::Default =>
            {
                let bits = match config.difficulty {
                    Difficulty::Easiest | Difficulty::Easy => 0x0200,
                    Difficulty::Normal => 0x0300,
                    Difficulty::Hard => 0x0100,
                    Difficulty::Hardest => 0x0000,
                    Difficulty::Default => 0x0300,
                };
                dsw = (dsw & !0x0300) | bits;
            }
            _ => {}
        }
        if config.region == Region::Japan && self.hw.variant == Variant::Downtown {
            dsw |= 0x0001;
        }
        self.hw.in_dsw = dsw;
    }

    fn state(&mut self, io: &mut StateIo) {
        self.maincpu.state(io);
        self.subcpu.state(io);
        self.hw.state(io);
        self.coins.state(io);
        self.mixer.state(io);
        self.audio_frac_out.state(io);
    }

    fn nvram(&self) -> Option<&[u8]> {
        match self.hw.variant {
            Variant::Calibr50 | Variant::Usclssic => Some(&self.hw.nvram),
            Variant::Downtown => Some(&self.hw.downtown_prot),
            _ => None,
        }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        match self.hw.variant {
            Variant::Calibr50 | Variant::Usclssic => {
                let len = data.len().min(self.hw.nvram.len());
                self.hw.nvram[..len].copy_from_slice(&data[..len]);
            }
            Variant::Downtown => {
                let len = data.len().min(self.hw.downtown_prot.len());
                self.hw.downtown_prot[..len].copy_from_slice(&data[..len]);
            }
            _ => {}
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.hw.main_ram)
    }
}

/// Reconstructs MAME's 65C02 `"sub"` region memory image (handling `ROM_RELOAD`).
fn build_sub_rom_memory(variant: Variant, raw: &[u8]) -> (Vec<u8>, usize) {
    if raw.is_empty() {
        return (vec![0xEA; 0x10000], 1);
    }
    match variant {
        Variant::Tndrcade | Variant::TndrcadeJ => {
            // 0x02C000 region: raw (0x20000) loaded at 0x04000 and reloaded at 0x0C000
            let mut mem = vec![0u8; 0x2C000];
            let n = raw.len().min(0x20000);
            mem[0x04000..0x04000 + n].copy_from_slice(&raw[..n]);
            mem[0x0C000..0x0C000 + n].copy_from_slice(&raw[..n]);
            (mem, (0x2C000 - 0xC000) / 0x4000)
        }
        Variant::Downtown | Variant::Usclssic | Variant::Calibr50 => {
            // 0x04C000 region: raw (0x40000) loaded at 0x04000 and reloaded at 0x0C000
            let mut mem = vec![0u8; 0x4C000];
            let n = raw.len().min(0x40000);
            mem[0x04000..0x04000 + n].copy_from_slice(&raw[..n]);
            mem[0x0C000..0x0C000 + n].copy_from_slice(&raw[..n]);
            (mem, (0x4C000 - 0xC000) / 0x4000)
        }
        Variant::Twineagl | Variant::Metafox => {
            // 0x010000 region: raw (0x2000) repeated at 0x6000, 0x8000, 0xA000, 0xC000, 0xE000
            let mut mem = vec![0u8; 0x10000];
            let n = raw.len().min(0x2000);
            for base in [0x6000, 0x8000, 0xA000, 0xC000, 0xE000] {
                mem[base..base + n].copy_from_slice(&raw[..n]);
            }
            (mem, 1)
        }
        Variant::Arbalest => {
            // 0x010000 region: raw (0x4000) at 0x6000, 0xA000, and first 0x2000 at 0xE000
            let mut mem = vec![0u8; 0x10000];
            let n = raw.len().min(0x4000);
            mem[0x6000..0x6000 + n].copy_from_slice(&raw[..n]);
            mem[0xA000..0xA000 + n].copy_from_slice(&raw[..n]);
            let n2 = raw.len().min(0x2000);
            mem[0xE000..0xE000 + n2].copy_from_slice(&raw[..n2]);
            (mem, 1)
        }
    }
}

#[inline]
fn read_be16(mem: &[u8], off: usize) -> u16 {
    if off + 1 < mem.len() { u16::from_be_bytes([mem[off], mem[off + 1]]) } else { 0xFFFF }
}

#[inline]
fn write_be16(mem: &mut [u8], off: usize, data: u16, mask: u16) {
    if off + 1 < mem.len() {
        let cur = u16::from_be_bytes([mem[off], mem[off + 1]]);
        let next = (cur & !mask) | (data & mask);
        let b = next.to_be_bytes();
        mem[off] = b[0];
        mem[off + 1] = b[1];
    }
}

fn create_driver(
    rom_set: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(DowntownDriver::new(rom_set, config)))
}
