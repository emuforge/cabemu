//! Seibu Kaihatsu Raiden II New / Raiden DX V33 & New Zero Team / Zero Team 2000 arcade board driver.
//!
//! Hardware:
//! - Main CPU: NEC V33A @ 16 MHz (`32 MHz / 2`)
//! - Protection/Math: SEI333 (`COPX-D3`) 128 KiB lookup ROM + hardware `sqrt` + SEI25x sprite protection
//! - Audio:
//!   - `r2dx_v33` / `r2dx_v33_r2`: Single banked OKI MSM6295 (`1.0227 MHz`, Pin 7 high, 4 x 256 KiB banks)
//!   - `nzeroteam*` / `zerotm2k`: Seibu Z80 sound board (`3.579545 MHz`) + YM3812 + OKI MSM6295
//! - Storage: Serial 93C46 16-bit EEPROM (`r2dx_v33*`, `zerotm2k`)
//! - Video: 320x240 (`Rotate270` for Raiden II New / DX V33) or 320x256 (`Horizontal` for Zero Team V33),
//!   4 tilemaps (BG/MID/FG 16x16, TX 8x8), SEI25x sprites, 2048-entry `xBGR_555` palette, 50% alpha blending,
//!   Seibu CRTC.
//!
//! Reference: MAME `seibu/r2dx_v33.cpp`, `seibu/raiden2_v.cpp`, `seibu/r2crypt.cpp` (BSD-3-Clause / LGPL-2.1+).

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::levels::{MSM6295, route};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE, Framebuffer};
use forge_oki6295::Oki6295;
use forge_state::{StateIo, Stateful};
use forge_v30::{Bus as V30Bus, Model as V30Model, V30};

use crate::{ArcadeDriver, ArcadePad, Difficulty, DriverConfig, FrameInput, VideoFrame};

use super::r2crypt::{raiden2_decrypt_sprites, zeroteam_decrypt_sprites};
use super::r2dx_v33_roms::ROM_SETS;
use super::raiden2::{RAIDEN_BLENDED_COLORS, Raiden2Video, SpriteProt, ZEROTEAM_BLENDED_COLORS};
use super::seibu_sound::{SeibuFmKind, SeibuSound, SeibuSoundConfig};
use super::sprites::{GfxSheet, decode_raiden2_chars, decode_raiden2_tiles};

const V33_CLOCK_HZ: u32 = 16_000_000;
const Z80_CLOCK_HZ: u32 = 3_579_545;
const OKI_CLOCK_HZ: u32 = 1_022_727;
const REFRESH_HZ: f64 = 55.47;
const VBLANK_VEC: u8 = 0xC0 / 4; // 0x30
const SLICES_PER_FRAME: usize = 64;

/// Microwire 93C46 serial EEPROM (64 x 16-bit big-endian words = 128 bytes).
#[derive(Clone, Debug)]
struct Eeprom93c46x16 {
    bytes: [u8; 128],
    cs: bool,
    clk: bool,
    di: bool,
    do_line: bool,
    write_enabled: bool,
    phase: u8, // 0=idle/wait-start, 1=cmd(8 bits), 2=read-out, 3=write-in, 4=wral-in
    bit_count: u8,
    cmd: u8,
    addr: u8,
    shift_reg: u16,
}

impl Eeprom93c46x16 {
    fn new(initial_be_bytes: &[u8]) -> Self {
        let mut bytes = [0xFFu8; 128];
        let copy_len = initial_be_bytes.len().min(128);
        bytes[..copy_len].copy_from_slice(&initial_be_bytes[..copy_len]);
        Self {
            bytes,
            cs: false,
            clk: false,
            di: false,
            do_line: true,
            write_enabled: false,
            phase: 0,
            bit_count: 0,
            cmd: 0,
            addr: 0,
            shift_reg: 0,
        }
    }

    #[inline]
    fn read_word_be(&self, addr: u8) -> u16 {
        let idx = usize::from(addr & 0x3F) * 2;
        u16::from_be_bytes([self.bytes[idx], self.bytes[idx + 1]])
    }

    #[inline]
    fn write_word_be(&mut self, addr: u8, val: u16) {
        let idx = usize::from(addr & 0x3F) * 2;
        let [hi, lo] = val.to_be_bytes();
        self.bytes[idx] = hi;
        self.bytes[idx + 1] = lo;
    }

    fn reset_pins(&mut self) {
        self.cs = false;
        self.clk = false;
        self.di = false;
        self.do_line = true;
        self.phase = 0;
        self.bit_count = 0;
        self.cmd = 0;
        self.addr = 0;
        self.shift_reg = 0;
    }

    fn set_di(&mut self, di: bool) {
        self.di = di;
    }

    fn set_cs(&mut self, cs: bool) {
        if !cs {
            self.phase = 0;
            self.bit_count = 0;
            self.do_line = true;
        }
        self.cs = cs;
    }

    fn set_clk(&mut self, clk: bool) {
        let rising = !self.clk && clk;
        self.clk = clk;
        if !rising || !self.cs {
            return;
        }

        match self.phase {
            0 => {
                if self.di {
                    self.phase = 1;
                    self.bit_count = 0;
                    self.cmd = 0;
                }
            }
            1 => {
                self.cmd = (self.cmd << 1) | u8::from(self.di);
                self.bit_count += 1;
                if self.bit_count == 8 {
                    let opcode = (self.cmd >> 6) & 3;
                    let addr = self.cmd & 0x3F;
                    self.addr = addr;
                    match opcode {
                        0b10 => {
                            // READ: dummy 0 immediately after last address bit, then D15..D0.
                            self.shift_reg = self.read_word_be(addr);
                            self.bit_count = 16;
                            self.do_line = false;
                            self.phase = 2;
                        }
                        0b01 => {
                            self.shift_reg = 0;
                            self.bit_count = 0;
                            self.phase = 3;
                        }
                        0b11 => {
                            if self.write_enabled {
                                self.write_word_be(addr, 0xFFFF);
                            }
                            self.do_line = true;
                            self.phase = 0;
                        }
                        _ => match (addr >> 4) & 3 {
                            0b00 => {
                                self.write_enabled = false;
                                self.phase = 0;
                            }
                            0b11 => {
                                self.write_enabled = true;
                                self.phase = 0;
                            }
                            0b10 => {
                                if self.write_enabled {
                                    self.bytes.fill(0xFF);
                                }
                                self.do_line = true;
                                self.phase = 0;
                            }
                            0b01 => {
                                self.shift_reg = 0;
                                self.bit_count = 0;
                                self.phase = 4;
                            }
                            _ => unreachable!(),
                        },
                    }
                }
            }
            2 => {
                if self.bit_count > 0 {
                    self.do_line = (self.shift_reg & 0x8000) != 0;
                    self.shift_reg <<= 1;
                    self.bit_count -= 1;
                } else {
                    self.do_line = true;
                    self.phase = 0;
                }
            }
            3 => {
                self.shift_reg = (self.shift_reg << 1) | u16::from(self.di);
                self.bit_count += 1;
                if self.bit_count == 16 {
                    if self.write_enabled {
                        self.write_word_be(self.addr, self.shift_reg);
                    }
                    self.do_line = true;
                    self.phase = 0;
                }
            }
            4 => {
                self.shift_reg = (self.shift_reg << 1) | u16::from(self.di);
                self.bit_count += 1;
                if self.bit_count == 16 {
                    if self.write_enabled {
                        let [hi, lo] = self.shift_reg.to_be_bytes();
                        for pair in self.bytes.as_chunks_mut::<2>().0 {
                            pair[0] = hi;
                            pair[1] = lo;
                        }
                    }
                    self.do_line = true;
                    self.phase = 0;
                }
            }
            _ => {
                self.phase = 0;
            }
        }
    }

    #[inline]
    fn read_do(&self) -> bool {
        self.do_line
    }

    fn load_be_bytes(&mut self, data: &[u8]) {
        if data.len() < 128 {
            return;
        }
        self.bytes.copy_from_slice(&data[..128]);
    }
}

impl Stateful for Eeprom93c46x16 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E946", 1, |io, _| {
            self.bytes.state(io);
            self.cs.state(io);
            self.clk.state(io);
            self.di.state(io);
            self.do_line.state(io);
            self.write_enabled.state(io);
            self.phase.state(io);
            self.bit_count.state(io);
            self.cmd.state(io);
            self.addr.state(io);
            self.shift_reg.state(io);
        });
    }
}

/// Hardware sub-variant for `r2dx_v33.cpp` boards.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum R2dxVariant {
    /// `r2dx_v33`, `r2dx_v33_r2`: banked 4 MiB ROM, 93C46 EEPROM, standalone banked OKI6295.
    R2dxV33,
    /// `nzeroteam`, `nzeroteama`, `nzeroteamb`: fixed 1 MiB ROM, DIP switches, Seibu Z80+YM3812+OKI sound.
    NewZeroTeam,
    /// `zerotm2k`: fixed 1 MiB ROM, 93C46 EEPROM, unencrypted sprites, BG bitswap, Seibu Z80 sound.
    ZeroTeam2000,
}

impl R2dxVariant {
    fn from_shortname(name: &str) -> Self {
        match name {
            "r2dx_v33" | "r2dx_v33_r2" => Self::R2dxV33,
            "zerotm2k" => Self::ZeroTeam2000,
            _ => Self::NewZeroTeam,
        }
    }

    fn init_banks(self) -> (u32, u32, u32, u32) {
        match self {
            Self::R2dxV33 => (0, 6, 2, 0),
            Self::NewZeroTeam | Self::ZeroTeam2000 => (0, 2, 1, 0),
        }
    }
}

/// Internal board state for V33 bus access.
struct R2dxBoard {
    variant: R2dxVariant,
    main_rom: Vec<u8>,
    math_rom: Vec<u8>,
    ram: Vec<u8>, // 0x20000 bytes (0x00000..=0x1FFFF)

    // r2dx_v33 banking
    r2dx_bank: u8,
    r2dx_game_select: u8,
    oki_bank: u8,

    // SEI333 math registers
    dx: u16,
    dy: u16,
    angle: u16,
    sdist: u32,

    // COPX-D3 MCU table registers
    mcu_prog: Vec<u16>, // 0x800 words
    mcu_prog_offs: u16,

    // Sprite protection (r2dx_v33)
    sprite_prot: SpriteProt,

    // EEPROM (r2dx_v33, zerotm2k)
    eeprom: Option<Eeprom93c46x16>,

    // Audio: either standalone banked OKI (r2dx_v33) or full Seibu Z80 sound board
    sound: Option<SeibuSound>,
    r2dx_oki: Oki6295,
    r2dx_oki_rom: Vec<u8>,
    r2dx_oki_cyc_acc: u64,
    r2dx_oki_buf: Vec<i16>,

    // Video
    video: Raiden2Video,

    // Inputs
    p1_p2: u16,
    p3_p4: u16,
    system_port: u16,
    dsw: u16,

    // IRQ
    irq_pending: bool,
}

impl R2dxBoard {
    #[inline]
    fn read_ram_u16(&self, addr: u32) -> u16 {
        let a = (addr as usize) & 0x1FFFF;
        let lo = self.ram[a];
        let hi = self.ram[(a + 1) & 0x1FFFF];
        u16::from_le_bytes([lo, hi])
    }

    #[inline]
    fn read_rom_byte_from(
        variant: R2dxVariant,
        main_rom: &[u8],
        game_select: u8,
        bank: u8,
        addr: u32,
    ) -> u8 {
        match variant {
            R2dxVariant::R2dxV33 => {
                if (0x20000..=0x2FFFF).contains(&addr) {
                    let base = if game_select != 0 { 0x300000 } else { 0x100000 };
                    let off = base + (usize::from(bank & 0x0F) << 16) + ((addr - 0x20000) as usize);
                    main_rom.get(off).copied().unwrap_or(0xFF)
                } else if (0x30000..=0xFFFFF).contains(&addr) {
                    let base = if game_select != 0 { 0x230000 } else { 0x030000 };
                    let off = base + ((addr - 0x30000) as usize);
                    main_rom.get(off).copied().unwrap_or(0xFF)
                } else {
                    0xFF
                }
            }
            R2dxVariant::NewZeroTeam | R2dxVariant::ZeroTeam2000 => {
                main_rom.get(addr as usize).copied().unwrap_or(0xFF)
            }
        }
    }

    #[inline]
    fn read_rom_byte(&self, addr: u32) -> u8 {
        Self::read_rom_byte_from(
            self.variant,
            &self.main_rom,
            self.r2dx_game_select,
            self.r2dx_bank,
            addr,
        )
    }

    fn tilemap_dma(&mut self) {
        let mut src = 0x0D000u32;
        for i in 0..(0x2800 / 2) {
            let w = self.read_ram_u16(src);
            self.video.videoram_private_w(i, w);
            src += 2;
        }
    }

    fn pal_dma(&mut self) {
        let mut src = 0x1F000u32;
        for i in 0..(0x1000 / 2) {
            let w = self.read_ram_u16(src);
            self.video.paletteram_w(i, w);
            src += 2;
        }
    }

    fn tile_bank_w(&mut self, data: u8) {
        self.video.bg_bank = u32::from((data >> 4) & 1);
        self.video.mid_bank = 2 + u32::from((data >> 5) & 1);
        self.video.fg_bank = 4 | u32::from(data & 3);
    }

    fn rdx_eeprom_w(&mut self, data: u8) {
        if let Some(ee) = self.eeprom.as_mut() {
            ee.set_clk((data & 0x10) != 0);
            ee.set_di((data & 0x20) != 0);
            ee.set_cs((data & 0x08) != 0);
        }
        self.r2dx_game_select = (data >> 2) & 1;
        self.video.tx_bank = u32::from(self.r2dx_game_select);
        self.oki_bank = data & 3;
    }

    fn zerotm2k_eeprom_w(&mut self, data: u16) {
        if let Some(ee) = self.eeprom.as_mut() {
            ee.set_clk((data & 0x0002) != 0);
            ee.set_di((data & 0x0004) != 0);
            ee.set_cs((data & 0x0001) != 0);
        }
    }

    #[inline]
    fn angle_r(&self) -> u16 {
        let idx = (usize::from(self.dy & 0xFF) << 8) | usize::from(self.dx & 0xFF);
        u16::from(self.math_rom.get(idx).copied().unwrap_or(0))
    }

    #[inline]
    fn dist_r(&self) -> u16 {
        f64::from(self.sdist).sqrt() as u16
    }

    #[inline]
    fn sin_r(&self) -> u16 {
        let off = 0x10000 + usize::from(self.angle & 0xFF) * 4;
        let lo = self.math_rom.get(off).copied().unwrap_or(0);
        let hi = self.math_rom.get(off + 1).copied().unwrap_or(0);
        u16::from_le_bytes([lo, hi])
    }

    #[inline]
    fn cos_r(&self) -> u16 {
        let off = 0x10000 + usize::from(self.angle & 0xFF) * 4;
        let lo = self.math_rom.get(off + 2).copied().unwrap_or(0);
        let hi = self.math_rom.get(off + 3).copied().unwrap_or(0);
        u16::from_le_bytes([lo, hi])
    }

    fn read_word_io(&mut self, addr: u32) -> u16 {
        match addr {
            0x00430 => self.angle_r(),
            0x00432 => self.dist_r(),
            0x00434 => self.sin_r(),
            0x00436 => self.cos_r(),
            0x00600..=0x0063E => self.video.crtc.read_word(((addr - 0x00600) >> 1) as usize),
            0x006C0 if self.variant == R2dxVariant::R2dxV33 => self.sprite_prot.off,
            0x006C2 if self.variant == R2dxVariant::R2dxV33 => self.sprite_prot.src_addr[0],
            0x006DC if self.variant == R2dxVariant::R2dxV33 => self.sprite_prot.maxx,
            0x00740 => match self.variant {
                R2dxVariant::R2dxV33 => 0xFFFF, // r2dx_debug_r
                R2dxVariant::NewZeroTeam => self.dsw,
                R2dxVariant::ZeroTeam2000 => self.p3_p4,
            },
            0x00744 => {
                let mut v = self.p1_p2;
                if self.variant == R2dxVariant::ZeroTeam2000 {
                    let do_bit = self.eeprom.as_ref().is_some_and(Eeprom93c46x16::read_do);
                    v = (v & 0x7FFF) | (u16::from(do_bit) << 15);
                }
                v
            }
            0x0074C => {
                let mut v = self.system_port;
                if self.variant == R2dxVariant::R2dxV33 {
                    let do_bit = self.eeprom.as_ref().is_some_and(Eeprom93c46x16::read_do);
                    v = (v & !0x0010) | (u16::from(do_bit) << 4);
                }
                v
            }
            0x00762 if self.variant == R2dxVariant::R2dxV33 => self.sprite_prot.dst1,
            0x00780..=0x0079E => {
                if self.variant == R2dxVariant::R2dxV33 {
                    if addr == 0x00780 { u16::from(self.r2dx_oki.read_status()) } else { 0xFFFF }
                } else if let Some(snd) = self.sound.as_mut() {
                    let reg = ((addr - 0x00780) >> 2) as usize;
                    u16::from(snd.main_read(reg))
                } else {
                    0xFFFF
                }
            }
            _ => 0xFFFF,
        }
    }

    fn write_word_io(&mut self, addr: u32, data: u16, mask: u16) {
        match addr {
            0x00400 => self.tilemap_dma(),
            0x00402 => self.pal_dma(),
            0x00404 if self.variant == R2dxVariant::R2dxV33 => {
                self.r2dx_bank = (data & 0x0F) as u8;
            }
            0x00406 if self.variant == R2dxVariant::R2dxV33 => {
                if (mask & 0x00FF) != 0 {
                    self.tile_bank_w(data as u8);
                }
            }
            0x00420 => self.dx = (self.dx & !mask) | (data & mask),
            0x00422 => self.dy = (self.dy & !mask) | (data & mask),
            0x00424 => {
                self.sdist =
                    (self.sdist & (0xFFFF_0000 | u32::from(!mask))) | u32::from(data & mask);
            }
            0x00426 => {
                self.sdist = (self.sdist & (0x0000_FFFF | (u32::from(!mask) << 16)))
                    | (u32::from(data & mask) << 16);
            }
            0x00428 => self.angle = (self.angle & !mask) | (data & mask),
            0x00600..=0x0063E => {
                let reg = ((addr - 0x00600) >> 1) as usize;
                self.video.crtc.write_word(reg, data, mask);
            }
            0x0068E => {
                self.video.copy_spriteram_from_bytes(&self.ram[0x0C000..0x0D000]);
            }
            0x006B0 => {
                let idx = usize::from(self.mcu_prog_offs) * 2;
                if idx < self.mcu_prog.len() {
                    self.mcu_prog[idx] = data;
                }
            }
            0x006B2 => {
                let idx = usize::from(self.mcu_prog_offs) * 2 + 1;
                if idx < self.mcu_prog.len() {
                    self.mcu_prog[idx] = data;
                }
            }
            0x006BC => {
                self.mcu_prog_offs = data;
            }
            0x006C0 if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.off = (self.sprite_prot.off & !mask) | (data & mask);
            }
            0x006C2 if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.src_addr[0] =
                    (self.sprite_prot.src_addr[0] & !mask) | (data & mask);
            }
            0x006C6 if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.dst1 = (self.sprite_prot.dst1 & !mask) | (data & mask);
            }
            0x006D8 if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.x = (self.sprite_prot.x & !mask) | (data & mask);
            }
            0x006DA if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.y = (self.sprite_prot.y & !mask) | (data & mask);
            }
            0x006DC if self.variant == R2dxVariant::R2dxV33 => {
                self.sprite_prot.maxx = (self.sprite_prot.maxx & !mask) | (data & mask);
            }
            0x006DE if self.variant == R2dxVariant::R2dxV33 => {
                let mut prot = self.sprite_prot.clone();
                let variant = self.variant;
                let game_select = self.r2dx_game_select;
                let bank = self.r2dx_bank;
                let main_rom = &self.main_rom;
                prot.trigger_src_w(data, &mut self.ram, |a| {
                    Self::read_rom_byte_from(variant, main_rom, game_select, bank, a)
                });
                self.sprite_prot = prot;
            }
            0x00700 if self.variant == R2dxVariant::R2dxV33 => {
                if (mask & 0x00FF) != 0 {
                    self.rdx_eeprom_w(data as u8);
                }
            }
            0x00748 if self.variant == R2dxVariant::ZeroTeam2000 => {
                self.zerotm2k_eeprom_w(data);
            }
            0x00780..=0x0079E => {
                if self.variant == R2dxVariant::R2dxV33 {
                    if addr == 0x00780 && (mask & 0x00FF) != 0 {
                        let bank = usize::from(self.oki_bank & 3) * 0x40000;
                        let rom = if bank < self.r2dx_oki_rom.len() {
                            &self.r2dx_oki_rom[bank..]
                        } else {
                            &self.r2dx_oki_rom
                        };
                        self.r2dx_oki.write(data as u8, rom);
                    }
                } else if (mask & 0x00FF) != 0
                    && let Some(snd) = self.sound.as_mut()
                {
                    let reg = ((addr - 0x00780) >> 2) as usize;
                    snd.main_write(reg, data as u8);
                }
            }
            _ => {}
        }
    }

    fn step_r2dx_oki(&mut self, main_cycles: u64, render_audio: bool) {
        let oki_period = u64::from(V33_CLOCK_HZ) * 132;
        self.r2dx_oki_cyc_acc += main_cycles * u64::from(OKI_CLOCK_HZ);
        let bank = usize::from(self.oki_bank & 3) * 0x40000;
        let rom = if bank < self.r2dx_oki_rom.len() {
            &self.r2dx_oki_rom[bank..]
        } else {
            &self.r2dx_oki_rom
        };
        while self.r2dx_oki_cyc_acc >= oki_period {
            self.r2dx_oki_cyc_acc -= oki_period;
            let s = self.r2dx_oki.step_sample(rom);
            if render_audio {
                self.r2dx_oki_buf.push(s);
            }
        }
    }
}

impl V30Bus for R2dxBoard {
    fn read_u8(&mut self, addr: u32) -> u8 {
        let a = addr & 0xFFFFF;
        match a {
            0x00000..=0x003FF | 0x00800..=0x1FFFF => self.ram[a as usize],
            0x20000..=0xFFFFF => self.read_rom_byte(a),
            _ => {
                let w = self.read_word_io(a & !1);
                if (a & 1) == 0 { w as u8 } else { (w >> 8) as u8 }
            }
        }
    }

    fn write_u8(&mut self, addr: u32, val: u8) {
        let a = addr & 0xFFFFF;
        match a {
            0x00000..=0x003FF | 0x00800..=0x1FFFF => {
                self.ram[a as usize] = val;
            }
            0x20000..=0xFFFFF => {}
            _ => {
                let word_addr = a & !1;
                if (a & 1) == 0 {
                    self.write_word_io(word_addr, u16::from(val), 0x00FF);
                } else {
                    self.write_word_io(word_addr, u16::from(val) << 8, 0xFF00);
                }
            }
        }
    }

    fn read_u16(&mut self, addr: u32) -> u16 {
        let a = addr & 0xFFFFF;
        if (a & 1) == 0 {
            if a <= 0x003FE || (0x00800..=0x1FFFE).contains(&a) {
                return u16::from_le_bytes([self.ram[a as usize], self.ram[(a + 1) as usize]]);
            }
            if (0x00400..=0x007FE).contains(&a) {
                return self.read_word_io(a);
            }
        }
        let lo = self.read_u8(a);
        let hi = self.read_u8(a.wrapping_add(1));
        u16::from_le_bytes([lo, hi])
    }

    fn write_u16(&mut self, addr: u32, val: u16) {
        let a = addr & 0xFFFFF;
        if (a & 1) == 0 {
            if a <= 0x003FE || (0x00800..=0x1FFFE).contains(&a) {
                let [lo, hi] = val.to_le_bytes();
                self.ram[a as usize] = lo;
                self.ram[(a + 1) as usize] = hi;
                return;
            }
            if (0x00400..=0x007FE).contains(&a) {
                self.write_word_io(a, val, 0xFFFF);
                return;
            }
        }
        let [lo, hi] = val.to_le_bytes();
        self.write_u8(a, lo);
        self.write_u8(a.wrapping_add(1), hi);
    }

    fn poll_irq(&mut self) -> Option<u8> {
        if self.irq_pending { Some(VBLANK_VEC) } else { None }
    }

    fn ack_irq(&mut self, _vector: u8) {
        self.irq_pending = false;
    }

    /// Everything but the I/O window at `400h`: RAM, which only this CPU writes, and the
    /// program ROM (MAME `r2dx_v33.cpp` `rdx_v33_map`).
    fn read_is_pure(&self, addr: u32) -> bool {
        !(0x00400..0x00800).contains(&(addr & 0xF_FFFF))
    }
}

/// Seibu V33A arcade driver (`r2dx_v33`, `r2dx_v33_r2`, `nzeroteam*`, `zerotm2k`).
pub struct R2dxV33Driver {
    desc: &'static RomSetDesc,
    cpu: V30,
    board: R2dxBoard,
    framebuffer: Framebuffer,
    audio_mixer: AudioMixer,
    audio_frac: u64,
    config: DriverConfig,
}

impl R2dxV33Driver {
    /// Constructs a new V33A board instance from a loaded ROM set and configuration.
    pub fn new(loaded: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let desc = loaded.desc;
        let variant = R2dxVariant::from_shortname(desc.shortname);

        let main_rom = loaded.region("maincpu").ok_or("missing maincpu region")?.to_vec();
        let math_rom = loaded.region("math").ok_or("missing math region")?.to_vec();
        let chars_raw = loaded.region("chars").ok_or("missing chars region")?;
        let mut tiles_raw = loaded.region("tiles").ok_or("missing tiles region")?.to_vec();
        let mut sprites_raw = loaded.region("sprites").ok_or("missing sprites region")?.to_vec();
        let oki_rom = loaded.region("oki").ok_or("missing oki region")?.to_vec();

        // Variant-specific ROM decryption / descrambling.
        match variant {
            R2dxVariant::R2dxV33 => {
                raiden2_decrypt_sprites(&mut sprites_raw);
            }
            R2dxVariant::NewZeroTeam => {
                let dec_len = sprites_raw.len().min(0x400000);
                zeroteam_decrypt_sprites(&mut sprites_raw, dec_len);
            }
            R2dxVariant::ZeroTeam2000 => {
                // Unencrypted sprites; BG tile ROM [0x100000..0x180000] swaps address bits 5 and 6.
                if tiles_raw.len() >= 0x180000 {
                    let src = &tiles_raw[0x100000..0x180000];
                    let mut buf = vec![0u8; 0x80000];
                    for (i, slot) in buf.iter_mut().enumerate() {
                        let b5 = (i >> 5) & 1;
                        let b6 = (i >> 6) & 1;
                        let mapped = (i & !0x60) | (b5 << 6) | (b6 << 5);
                        *slot = src[mapped];
                    }
                    tiles_raw[0x100000..0x180000].copy_from_slice(&buf);
                }
            }
        }

        let chars_gfx = decode_raiden2_chars(chars_raw);
        let tiles_gfx = decode_raiden2_tiles(&tiles_raw);
        let sprites_gfx = GfxSheet::decode_16x16_packed_lsb(&sprites_raw);

        let (spri_order, blend_table) = match variant {
            R2dxVariant::R2dxV33 => ([0, 1, 2, 3, -1], RAIDEN_BLENDED_COLORS),
            R2dxVariant::NewZeroTeam | R2dxVariant::ZeroTeam2000 => {
                ([-1, 0, 1, 2, 3], ZEROTEAM_BLENDED_COLORS)
            }
        };

        let width = desc.screen.width as usize;
        let height = desc.screen.height as usize;
        let mut video = Raiden2Video::new(
            width,
            height,
            true,
            spri_order,
            blend_table,
            chars_gfx,
            tiles_gfx,
            sprites_gfx,
        );
        let (bg, fg, mid, tx) = variant.init_banks();
        video.reset(bg, fg, mid, tx);

        // EEPROM initialization.
        let eeprom = match variant {
            R2dxVariant::R2dxV33 => {
                let mut ee_bytes =
                    loaded.region("eeprom").map_or_else(|| vec![0u8; 0x80], |r| r.to_vec());
                if ee_bytes.iter().all(|&b| b == 0) {
                    ee_bytes.resize(0x80, 0xFF);
                    let tag: &[u8] =
                        if desc.shortname == "r2dx_v33_r2" { b"RAIDENII" } else { b"RAIDENDX" };
                    ee_bytes[..tag.len()].copy_from_slice(tag);
                }
                Some(Eeprom93c46x16::new(&ee_bytes))
            }
            R2dxVariant::ZeroTeam2000 => Some(Eeprom93c46x16::new(&[0xFF; 0x80])),
            R2dxVariant::NewZeroTeam => None,
        };

        // Sound subsystem.
        let sound = match variant {
            R2dxVariant::R2dxV33 => None,
            R2dxVariant::NewZeroTeam | R2dxVariant::ZeroTeam2000 => {
                let audio_rom = loaded.region("audiocpu").ok_or("missing audiocpu region")?;
                let cfg = SeibuSoundConfig {
                    fm_kind: SeibuFmKind::Ym3812,
                    z80_clock_hz: Z80_CLOCK_HZ,
                    fm_clock_hz: Z80_CLOCK_HZ,
                    oki_clock_hz: OKI_CLOCK_HZ,
                    has_oki2: false,
                    encrypted_z80: false,
                    bank_at_401a: true,
                    invert_coins: true,
                    coin_impulse_frames: 4,
                    godzilla_oki_bank_io: false,
                    fm_route: 1.0,
                    oki_route: 0.40,
                };
                Some(SeibuSound::new(cfg, audio_rom, oki_rom.clone(), Vec::new()))
            }
        };

        let mut r2dx_oki = Oki6295::new(true);
        r2dx_oki.reset();

        let board = R2dxBoard {
            variant,
            main_rom,
            math_rom,
            ram: vec![0; 0x20000],
            r2dx_bank: 0,
            r2dx_game_select: 0,
            oki_bank: 0,
            dx: 0,
            dy: 0,
            angle: 0,
            sdist: 0,
            mcu_prog: vec![0; 0x800],
            mcu_prog_offs: 0,
            sprite_prot: SpriteProt::default(),
            eeprom,
            sound,
            r2dx_oki,
            r2dx_oki_rom: oki_rom,
            r2dx_oki_cyc_acc: 0,
            r2dx_oki_buf: Vec::with_capacity(512),
            video,
            p1_p2: 0xFFFF,
            p3_p4: 0xFFFF,
            system_port: 0xFFFF,
            dsw: 0xFFFF,
            irq_pending: false,
        };

        let mut cpu = V30::with_model(V30Model::V33);
        cpu.reset();

        let mut driver = Self {
            desc,
            cpu,
            board,
            framebuffer: Framebuffer::new(desc.screen.width, desc.screen.height),
            audio_mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            audio_frac: 0,
            config: *config,
        };
        driver.apply_config(config);
        Ok(driver)
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let pack_player = |pad: ArcadePad| -> u16 {
            let mut b = 0xFFu16;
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
        };

        let mut p1 = pack_player(input.pads[0]);
        let mut p2 = pack_player(input.pads[1]);
        if self.board.variant == R2dxVariant::R2dxV33 {
            if input.pads[0].has(ArcadePad::COIN) {
                p1 &= !0x80;
            }
            if input.pads[1].has(ArcadePad::COIN) {
                p2 &= !0x80;
            }
        }
        self.board.p1_p2 = p1 | (p2 << 8);

        let p3 = pack_player(input.pads[2]);
        let p4 = pack_player(input.pads[3]);
        self.board.p3_p4 = p3 | (p4 << 8);

        let mut sys = 0xFFFFu16;
        if input.pads[0].has(ArcadePad::START) {
            sys &= !0x0001;
        }
        if input.pads[1].has(ArcadePad::START) {
            sys &= !0x0002;
        }
        let test = input.service_active || input.pads[0].has(ArcadePad::TEST);
        match self.board.variant {
            R2dxVariant::R2dxV33 => {
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0004;
                }
                if test {
                    sys &= !0x0040;
                }
            }
            R2dxVariant::NewZeroTeam => {
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0004;
                }
                if test {
                    self.board.dsw &= !0x8000;
                } else {
                    self.board.dsw |= 0x8000;
                }
            }
            R2dxVariant::ZeroTeam2000 => {
                if input.pads[2].has(ArcadePad::START) {
                    sys &= !0x0004;
                }
                if input.pads[3].has(ArcadePad::START) {
                    sys &= !0x0008;
                }
                if input.pads[0].has(ArcadePad::SERVICE) {
                    sys &= !0x0010;
                }
                if test {
                    sys &= !0x0020;
                }
            }
        }
        self.board.system_port = sys;

        let mut coins = 0u8;
        for (i, pad) in input.pads.iter().enumerate() {
            if pad.has(ArcadePad::COIN) {
                coins |= 1 << i;
            }
        }
        if let Some(snd) = self.board.sound.as_mut() {
            snd.update_coins(coins);
        }
    }

    fn compute_dsw(&self, config: &DriverConfig) -> u16 {
        let mut dsw = 0xFFFFu16;
        dsw &= !0x0300;
        dsw |= match config.difficulty {
            Difficulty::Easiest | Difficulty::Easy => 0x0100,
            Difficulty::Normal | Difficulty::Default => 0x0300,
            Difficulty::Hard => 0x0200,
            Difficulty::Hardest => 0x0000,
        };
        dsw
    }
}

impl ArcadeDriver for R2dxV33Driver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        match self.board.variant {
            R2dxVariant::R2dxV33 => {
                "Seibu V33A: NEC V33A 16MHz + SEI333 + OKI6295 1.02MHz + 93C46 EEPROM".to_owned()
            }
            R2dxVariant::NewZeroTeam => {
                "Seibu V33A Type B: NEC V33A 16MHz + SEI333 + Z80 3.58MHz + YM3812 + OKI6295"
                    .to_owned()
            }
            R2dxVariant::ZeroTeam2000 => {
                "Seibu V33A Type C: NEC V33A 16MHz + SEI333 + Z80 3.58MHz + YM3812 + OKI6295 + 93C46"
                    .to_owned()
            }
        }
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);
        if let Some(snd) = self.board.sound.as_mut() {
            snd.begin_frame();
        } else {
            self.board.r2dx_oki_buf.clear();
        }

        let speed_pct = u64::from(self.config.cpu_speed_percent.clamp(25, 400));
        let v33_hz = u64::from(V33_CLOCK_HZ) * speed_pct / 100;
        let main_frame_cycles = (v33_hz as f64 / REFRESH_HZ).round() as u32;
        let z80_frame_cycles = (f64::from(Z80_CLOCK_HZ) / REFRESH_HZ).round() as u64;

        let main_slice = (main_frame_cycles / SLICES_PER_FRAME as u32).max(1);
        let z80_slice = (z80_frame_cycles / SLICES_PER_FRAME as u64).max(1);
        let vblank_slice = (SLICES_PER_FRAME * 85) / 100;

        for slice in 0..SLICES_PER_FRAME {
            if slice == vblank_slice {
                if render_video && self.board.variant == R2dxVariant::R2dxV33 {
                    self.board.video.render(&mut self.framebuffer);
                }
                self.board.irq_pending = true;
            }

            let ran = u64::from(self.cpu.run(&mut self.board, main_slice));

            if let Some(snd) = self.board.sound.as_mut() {
                snd.step_cycles(z80_slice, render_audio);
            } else {
                self.board.step_r2dx_oki(ran, render_audio);
            }
        }

        if render_video && self.board.variant != R2dxVariant::R2dxV33 {
            self.board.video.render(&mut self.framebuffer);
        }

        let rate = u64::from(DEFAULT_SAMPLE_RATE);
        let num = rate * 100 + self.audio_frac;
        let denom = (REFRESH_HZ * 100.0).round() as u64;
        let samples_this_frame = (num / denom) as usize;
        self.audio_frac = num % denom;

        self.audio_mixer.begin_frame(samples_this_frame);
        if render_audio {
            if let Some(snd) = self.board.sound.as_ref() {
                snd.mix_into(&mut self.audio_mixer);
            } else {
                self.audio_mixer.mix_resampled_mono(&self.board.r2dx_oki_buf, route(0.50, MSM6295));
            }
        }
        self.audio_mixer.finish_frame(false);
    }

    fn reset(&mut self) {
        self.board.ram.fill(0);
        self.board.r2dx_bank = 0;
        self.board.r2dx_game_select = 0;
        self.board.oki_bank = 0;
        self.board.dx = 0;
        self.board.dy = 0;
        self.board.angle = 0;
        self.board.sdist = 0;
        self.board.mcu_prog.fill(0);
        self.board.mcu_prog_offs = 0;
        self.board.sprite_prot.reset();
        self.board.irq_pending = false;
        self.board.r2dx_oki.reset();
        self.board.r2dx_oki_cyc_acc = 0;
        self.board.r2dx_oki_buf.clear();
        if let Some(ee) = self.board.eeprom.as_mut() {
            ee.reset_pins();
        }
        if let Some(snd) = self.board.sound.as_mut() {
            snd.reset();
        }
        let (bg, fg, mid, tx) = self.board.variant.init_banks();
        self.board.video.reset(bg, fg, mid, tx);
        self.audio_mixer.reset();
        self.audio_frac = 0;
        self.cpu.reset();
    }

    fn video_frame(&self) -> VideoFrame<'_> {
        VideoFrame {
            rgba: self.framebuffer.rgba(),
            width: self.framebuffer.width(),
            height: self.framebuffer.height(),
        }
    }

    fn audio_samples(&self) -> &[i16] {
        self.audio_mixer.samples()
    }

    fn apply_config(&mut self, config: &DriverConfig) {
        self.config = *config;
        self.board.dsw = self.compute_dsw(config);
    }

    fn nvram(&self) -> Option<&[u8]> {
        self.board.eeprom.as_ref().map(|ee| ee.bytes.as_slice())
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if let Some(ee) = self.board.eeprom.as_mut() {
            ee.load_be_bytes(data);
        }
    }

    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"R2VX", 1, |io, _| {
            self.cpu.state(io);
            self.board.ram.state(io);
            self.board.r2dx_bank.state(io);
            self.board.r2dx_game_select.state(io);
            self.board.oki_bank.state(io);
            self.board.dx.state(io);
            self.board.dy.state(io);
            self.board.angle.state(io);
            self.board.sdist.state(io);
            self.board.mcu_prog.state(io);
            self.board.mcu_prog_offs.state(io);
            self.board.sprite_prot.state(io);
            if let Some(ee) = self.board.eeprom.as_mut() {
                ee.state(io);
            }
            if let Some(snd) = self.board.sound.as_mut() {
                snd.state(io);
            }
            self.board.r2dx_oki.state(io);
            self.board.r2dx_oki_cyc_acc.state(io);
            self.board.video.state(io);
            self.board.irq_pending.state(io);
            self.audio_mixer.state(io);
            self.audio_frac.state(io);
        });
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.board.ram)
    }
}

/// Creates a boxed [`R2dxV33Driver`] instance for the driver registry.
pub fn create_driver(
    loaded: &LoadedRomSet,
    config: &DriverConfig,
) -> Result<Box<dyn ArcadeDriver>, String> {
    Ok(Box::new(R2dxV33Driver::new(loaded, config)?))
}

/// Returns all static ROM set descriptors for `r2dx_v33` boards.
#[must_use]
pub fn rom_sets() -> &'static [RomSetDesc] {
    ROM_SETS
}
