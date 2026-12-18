//! Namco 20 Year Reunion / 25th Anniversary (`namco_20pacgal`) arcade board driver.
//!
//! Hardware architecture:
//! - CPU: Zilog Z8S180 (Z180) @ `18.432 MHz` (`73.728 MHz / 4`) with 20-bit MMU
//!   (`CBR`/`BBR`/`CBAR`), dual 16-bit Programmable Reload Timers (PRT0/PRT1), and ASCI0 stub
//! - Video: Dual CY37256P160 CPLD tilemap (288x224, ROT90 TATE), 64 hardware 16x16/32x32
//!   sprites with 256-byte CLUT, LFSR starfield, and 4096-pen banked palette PROM
//! - Audio: 3-voice Namco WSG (`96 kHz`) with 256-byte writable waveform RAM + 8-bit R2R DAC
//! - Storage: Microchip 93LC46A (128x8-bit Microwire serial EEPROM) on `20pacgal`/`25pacmano`
//!
//! Hardware details derived from audited MAME `mame0289` (`BSD-3-Clause`):
//! - `src/mame/namco/20pacgal.h` / `20pacgal.cpp` / `20pacgal_v.cpp`

use cab_rom::{LoadedRomSet, RomSetDesc};
use cab_sched::{AudioMixer, DEFAULT_SAMPLE_RATE};
use forge_namco_wsg::NamcoWsg;
use forge_state::{StateIo, Stateful};
use forge_z80::{Bus as Z80Bus, Cpu as Z80Cpu};

use super::namco_20pacgal_roms::REFRESH_HZ;
use crate::{ArcadeDriver, ArcadePad, DriverConfig, FrameInput, VideoFrame, frame};

/// Board driver identifier for Namco 20 Year Reunion / 25th Anniversary.
pub const DRIVER_ID: &str = "namco_20pacgal";

const SCREEN_W: usize = 288;
const SCREEN_H: usize = 224;
const SCREEN_PIXELS: usize = SCREEN_W * SCREEN_H;

/// Z8S180 clock (`73.728 MHz / 4 = 18.432 MHz`).
const CPU_CLOCK_HZ: u64 = 18_432_000;
/// Exact CPU cycles per frame (`18.432 MHz / (6.144 MHz / (396 * 256)) = 304,128`).
const CYCLES_PER_FRAME: u64 = 304_128;
/// Audio sub-slices per frame for tight WSG + DAC synchronization.
const AUDIO_SLICES: usize = 64;
const WSG_CLOCK_HZ: u64 = 96_000;

/// Microchip 93LC46A 128x8-bit Microwire serial EEPROM (7-bit address, 9-bit command).
#[derive(Clone, Debug)]
struct Eeprom93c46 {
    data: [u8; 128],
    cs: bool,
    clk: bool,
    phase: u8, // 0=idle, 1=cmd(9b), 2=data(8b), 3=read, 4=done
    bits: u16,
    count: u8,
    opcode: u8,
    addr: u8,
    read_bit: u8,
    out: bool,
    writable: bool,
}

impl Default for Eeprom93c46 {
    fn default() -> Self {
        Self::new()
    }
}

impl Eeprom93c46 {
    const fn new() -> Self {
        Self {
            data: [0xFF; 128],
            cs: false,
            clk: false,
            phase: 0,
            bits: 0,
            count: 0,
            opcode: 0,
            addr: 0,
            read_bit: 0,
            out: true,
            writable: false,
        }
    }

    fn wire(&mut self, cs: bool, clk: bool, di: bool) {
        let rise = clk && !self.clk;
        self.clk = clk;
        if !cs {
            self.cs = false;
            self.phase = 0;
            self.out = true;
            return;
        }
        self.cs = true;
        if rise {
            self.clock(di);
        }
    }

    fn clock(&mut self, di: bool) {
        match self.phase {
            0 => {
                if di {
                    self.phase = 1;
                    self.bits = 0;
                    self.count = 0;
                }
            }
            1 => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.count += 1;
                if self.count == 9 {
                    let op = ((self.bits >> 7) & 3) as u8;
                    let addr = (self.bits & 0x7F) as u8;
                    self.opcode = op;
                    self.addr = addr;
                    match op {
                        0 => match (addr >> 5) & 3 {
                            0 => {
                                self.writable = false;
                                self.phase = 4;
                            }
                            1 => {
                                self.phase = 2;
                                self.bits = 0;
                                self.count = 0;
                            }
                            2 => {
                                if self.writable {
                                    self.data.fill(0xFF);
                                }
                                self.phase = 4;
                            }
                            _ => {
                                self.writable = true;
                                self.phase = 4;
                            }
                        },
                        1 => {
                            self.phase = 2;
                            self.bits = 0;
                            self.count = 0;
                        }
                        2 => {
                            self.phase = 3;
                            self.read_bit = 0;
                            self.out = false; // dummy 0 bit
                        }
                        _ => {
                            if self.writable {
                                self.data[usize::from(addr)] = 0xFF;
                            }
                            self.phase = 4;
                        }
                    }
                }
            }
            2 => {
                self.bits = (self.bits << 1) | u16::from(di);
                self.count += 1;
                if self.count == 8 {
                    let val = self.bits as u8;
                    if self.writable {
                        if self.opcode == 1 {
                            self.data[usize::from(self.addr)] = val;
                        } else {
                            self.data.fill(val);
                        }
                    }
                    self.phase = 4;
                    self.out = true;
                }
            }
            3 => {
                let byte = self.data[usize::from(self.addr)];
                self.out = ((byte >> (7 - self.read_bit)) & 1) != 0;
                self.read_bit += 1;
                if self.read_bit == 8 {
                    self.read_bit = 0;
                    self.addr = (self.addr + 1) & 0x7F;
                }
            }
            _ => {
                self.out = true;
            }
        }
    }
}

impl Stateful for Eeprom93c46 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"E946", 1, |io, _| {
            io.bytes(&mut self.data);
            self.cs.state(io);
            self.clk.state(io);
            self.phase.state(io);
            self.bits.state(io);
            self.count.state(io);
            self.opcode.state(io);
            self.addr.state(io);
            self.read_bit.state(io);
            self.out.state(io);
            self.writable.state(io);
        });
    }
}

/// Z8S180 internal MMU, PRT timers, and interrupt controller state.
#[derive(Clone, Debug)]
struct Z180Peripherals {
    io_regs: [u8; 0x40],
    cbar: u8,
    cbr: u8,
    bbr: u8,
    icr: u8,
    il: u8,
    itc: u8,
    tcr: u8,
    tmdr0: u16,
    rldr0: u16,
    tmdr1: u16,
    rldr1: u16,
    tcr_read: bool,
    timer_prescale: u32,
    prt0_irq: bool,
    prt1_irq: bool,
    ext_int0: bool,
    last_cycle: u64,
}

impl Default for Z180Peripherals {
    fn default() -> Self {
        Self::new()
    }
}

impl Z180Peripherals {
    fn new() -> Self {
        Self {
            io_regs: [0; 0x40],
            cbar: 0xF0,
            cbr: 0,
            bbr: 0,
            icr: 0,
            il: 0,
            itc: 0x01, // INT0 enabled by default after Z180 reset
            tcr: 0,
            tmdr0: 0xFFFF,
            rldr0: 0xFFFF,
            tmdr1: 0xFFFF,
            rldr1: 0xFFFF,
            tcr_read: false,
            timer_prescale: 0,
            prt0_irq: false,
            prt1_irq: false,
            ext_int0: false,
            last_cycle: 0,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    #[inline]
    const fn translate(&self, addr: u16) -> u32 {
        let page = (addr >> 12) as u8;
        let ba = self.cbar & 0x0F;
        let ca = (self.cbar >> 4) & 0x0F;
        let base = if page >= ca {
            self.cbr
        } else if page >= ba {
            self.bbr
        } else {
            0
        };
        ((((base as u32) + (page as u32)) & 0xFF) << 12) | ((addr & 0x0FFF) as u32)
    }

    #[inline]
    const fn is_internal_io(&self, port: u16) -> bool {
        if (self.icr & 0x20) != 0 {
            return false;
        }
        let lo = (port & 0xFF) as u8;
        (lo & 0xC0) == (self.icr & 0xC0)
    }

    fn sync_timers(&mut self, now: u64) {
        if now <= self.last_cycle {
            return;
        }
        let delta = (now - self.last_cycle) as u32;
        self.last_cycle = now;
        self.timer_prescale = self.timer_prescale.saturating_add(delta);
        while self.timer_prescale >= 20 {
            self.timer_prescale -= 20;
            if (self.tcr & 0x01) != 0 {
                if self.tmdr0 == 0 {
                    self.tmdr0 = self.rldr0;
                    self.tcr |= 0x40;
                    if (self.tcr & 0x10) != 0 {
                        self.prt0_irq = true;
                    }
                } else {
                    self.tmdr0 = self.tmdr0.wrapping_sub(1);
                }
            }
            if (self.tcr & 0x02) != 0 {
                if self.tmdr1 == 0 {
                    self.tmdr1 = self.rldr1;
                    self.tcr |= 0x80;
                    if (self.tcr & 0x20) != 0 {
                        self.prt1_irq = true;
                    }
                } else {
                    self.tmdr1 = self.tmdr1.wrapping_sub(1);
                }
            }
        }
    }

    #[inline]
    const fn int0_active(&self) -> bool {
        self.ext_int0 && (self.itc & 0x01) != 0
    }

    #[inline]
    const fn internal_irq_pending(&self) -> bool {
        (self.prt0_irq && (self.tcr & 0x10) != 0) || (self.prt1_irq && (self.tcr & 0x20) != 0)
    }

    fn next_internal_event(&self, at: u64) -> u64 {
        if self.internal_irq_pending() {
            return at;
        }
        let mut soonest = u64::MAX;
        if (self.tcr & 0x11) == 0x11 {
            let cyc = (u64::from(self.tmdr0) + 1) * 20;
            soonest =
                soonest.min(at.saturating_add(cyc.saturating_sub(u64::from(self.timer_prescale))));
        }
        if (self.tcr & 0x22) == 0x22 {
            let cyc = (u64::from(self.tmdr1) + 1) * 20;
            soonest =
                soonest.min(at.saturating_add(cyc.saturating_sub(u64::from(self.timer_prescale))));
        }
        soonest
    }

    fn acknowledge(&mut self, allow_internal: bool) -> u8 {
        if self.int0_active() {
            self.ext_int0 = false;
            0xFF
        } else if allow_internal && self.prt0_irq && (self.tcr & 0x10) != 0 {
            (self.il & 0xE0) | 0x04
        } else if allow_internal && self.prt1_irq && (self.tcr & 0x20) != 0 {
            (self.il & 0xE0) | 0x06
        } else {
            0xFF
        }
    }

    fn read_reg(&mut self, reg: u8) -> u8 {
        match reg & 0x3F {
            0x04 => 0x02, // ASCI0 STAT0: TDRE=1 (transmit data register empty)
            0x05 => 0x02, // ASCI1 STAT1: TDRE=1
            0x0C => {
                if self.tcr_read {
                    self.tcr &= !0x40;
                    self.prt0_irq = false;
                    self.tcr_read = false;
                }
                self.tmdr0 as u8
            }
            0x0D => {
                if self.tcr_read {
                    self.tcr &= !0x40;
                    self.prt0_irq = false;
                    self.tcr_read = false;
                }
                (self.tmdr0 >> 8) as u8
            }
            0x0E => self.rldr0 as u8,
            0x0F => (self.rldr0 >> 8) as u8,
            0x10 => {
                self.tcr_read = true;
                self.tcr
            }
            0x14 => {
                if self.tcr_read {
                    self.tcr &= !0x80;
                    self.prt1_irq = false;
                    self.tcr_read = false;
                }
                self.tmdr1 as u8
            }
            0x15 => {
                if self.tcr_read {
                    self.tcr &= !0x80;
                    self.prt1_irq = false;
                    self.tcr_read = false;
                }
                (self.tmdr1 >> 8) as u8
            }
            0x16 => self.rldr1 as u8,
            0x17 => (self.rldr1 >> 8) as u8,
            0x33 => self.il,
            0x34 => self.itc,
            0x38 => self.cbr,
            0x39 => self.bbr,
            0x3A => self.cbar,
            0x3F => self.icr,
            r => self.io_regs[usize::from(r)],
        }
    }

    fn write_reg(&mut self, reg: u8, val: u8) {
        let r = reg & 0x3F;
        self.io_regs[usize::from(r)] = val;
        match r {
            0x0C => self.tmdr0 = (self.tmdr0 & 0xFF00) | u16::from(val),
            0x0D => self.tmdr0 = (self.tmdr0 & 0x00FF) | (u16::from(val) << 8),
            0x0E => self.rldr0 = (self.rldr0 & 0xFF00) | u16::from(val),
            0x0F => self.rldr0 = (self.rldr0 & 0x00FF) | (u16::from(val) << 8),
            0x10 => {
                self.tcr = (self.tcr & 0xC0) | (val & 0x3F);
                if (val & 0x10) == 0 {
                    self.prt0_irq = false;
                }
                if (val & 0x20) == 0 {
                    self.prt1_irq = false;
                }
            }
            0x14 => self.tmdr1 = (self.tmdr1 & 0xFF00) | u16::from(val),
            0x15 => self.tmdr1 = (self.tmdr1 & 0x00FF) | (u16::from(val) << 8),
            0x16 => self.rldr1 = (self.rldr1 & 0xFF00) | u16::from(val),
            0x17 => self.rldr1 = (self.rldr1 & 0x00FF) | (u16::from(val) << 8),
            0x33 => self.il = val & 0xE0,
            0x34 => self.itc = val,
            0x38 => self.cbr = val,
            0x39 => self.bbr = val,
            0x3A => self.cbar = val,
            0x3F => self.icr = val,
            _ => {}
        }
    }
}

impl Stateful for Z180Peripherals {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"Z180", 1, |io, _| {
            io.bytes(&mut self.io_regs);
            self.cbar.state(io);
            self.cbr.state(io);
            self.bbr.state(io);
            self.icr.state(io);
            self.il.state(io);
            self.itc.state(io);
            self.tcr.state(io);
            self.tmdr0.state(io);
            self.rldr0.state(io);
            self.tmdr1.state(io);
            self.rldr1.state(io);
            self.tcr_read.state(io);
            self.timer_prescale.state(io);
            self.prt0_irq.state(io);
            self.prt1_irq.state(io);
            self.ext_int0.state(io);
            self.last_cycle.state(io);
        });
    }
}

struct BoardState {
    rom: Vec<u8>,
    proms: Vec<u8>,
    is_25pacman_v3: bool,
    is_25pacmano: bool,
    sprite_pal_base: u8,
    z180: Z180Peripherals,
    video_ram: [u8; 0x800],
    work_ram: [u8; 0x1800],
    char_gfx_ram: [u8; 0x1000],
    galaga_extra_byte: u8,
    ram_48000: [u8; 0x2000],
    sprite_gfx_ram: [u8; 0x2000],
    sprite_ram: [u8; 0x180],
    sprite_clut: [u8; 0x100],
    stars_seed: [u8; 2],
    stars_ctrl: u8,
    flip: u8,
    game_selected: u8,
    irq_mask: u8,
    dac_val: u8,
    wsg: NamcoWsg,
    eeprom: Eeprom93c46,
    palette_rgba: Vec<[u8; 4]>,
    port_p1: u8,
    port_p2: u8,
    port_service: u8,
    /// Command state of the `25pacman` AM29LV200T flash (`FLASH_*`).
    flash_mode: u8,
}

/// AM29LV200T command states: array read, first and second unlock cycle seen, autoselect.
const FLASH_READ: u8 = 0;
const FLASH_UNLOCK1: u8 = 1;
const FLASH_UNLOCK2: u8 = 2;
const FLASH_AUTOSELECT: u8 = 3;
/// Autoselect codes in byte mode: AMD maker 0x01 at 0x00, AM29LV200T (top boot) 0x3B at 0x02
/// (MAME 0.289 `intelfsh.cpp`, `amd_29lv200t_device`).
const FLASH_MAKER_AMD: u8 = 0x01;
const FLASH_DEVICE_29LV200T: u8 = 0x3B;

/// Steps the byte-mode command decoder: `AA` to `0xAAA`, `55` to `0x555`, then `90` to `0xAAA`
/// enters autoselect; `F0` anywhere returns to array read. Program and erase commands leave the
/// array as it is (the board's flash holds the game, which never rewrites it in play).
fn flash_command(mode: u8, addr: usize, val: u8) -> u8 {
    if val == 0xF0 {
        return FLASH_READ;
    }
    match (mode, addr & 0xFFF, val) {
        (FLASH_READ | FLASH_AUTOSELECT, 0xAAA, 0xAA) => FLASH_UNLOCK1,
        (FLASH_UNLOCK1, 0x555, 0x55) => FLASH_UNLOCK2,
        (FLASH_UNLOCK2, 0xAAA, 0x90) => FLASH_AUTOSELECT,
        (FLASH_AUTOSELECT, _, _) => FLASH_AUTOSELECT,
        _ => FLASH_READ,
    }
}

impl BoardState {
    fn rebuild_palette(&mut self) {
        if self.palette_rgba.len() != 0x1040 {
            self.palette_rgba.resize(0x1040, [0, 0, 0, 255]);
        }
        let bank_off = usize::from(self.game_selected) * 0x1000;
        for i in 0..0x1000 {
            let b = self.proms.get(bank_off + i).copied().unwrap_or(0);
            let r = 0x21 * (b & 1) + 0x47 * ((b >> 1) & 1) + 0x97 * ((b >> 2) & 1);
            let g = 0x21 * ((b >> 3) & 1) + 0x47 * ((b >> 4) & 1) + 0x97 * ((b >> 5) & 1);
            let bl = 0x47 * ((b >> 6) & 1) + 0x97 * ((b >> 7) & 1);
            self.palette_rgba[i] = [r, g, bl, 255];
        }
        const STAR_MAP: [u8; 4] = [0x00, 0x47, 0x97, 0xDE];
        for i in 0..64 {
            let r = STAR_MAP[i & 3];
            let g = STAR_MAP[(i >> 2) & 3];
            let bl = STAR_MAP[(i >> 4) & 3];
            self.palette_rgba[0x1000 + i] = [r, g, bl, 255];
        }
    }

    #[inline]
    fn read_phys(&self, phys: u32) -> u8 {
        if self.is_25pacman_v3 {
            let p = phys as usize;
            return match p {
                0x04000..=0x047FF => self.video_ram[p - 0x04000],
                0x04800..=0x05FFF => self.work_ram[p - 0x04800],
                _ if self.flash_mode == FLASH_AUTOSELECT => match p & 0xFF {
                    0x00 => FLASH_MAKER_AMD,
                    0x02 => FLASH_DEVICE_29LV200T,
                    0x04 => 0x00,
                    _ => self.rom.get(p & 0x3FFFF).copied().unwrap_or(0xFF),
                },
                _ => self.rom.get(p & 0x3FFFF).copied().unwrap_or(0xFF),
            };
        }
        let p = phys as usize;
        match p {
            0x00000..=0x3FFFF => self.rom.get(p).copied().unwrap_or(0xFF),
            0x44000..=0x447FF => self.video_ram[p - 0x44000],
            0x44800..=0x45EFF => self.work_ram[p - 0x44800],
            0x47100 => self.galaga_extra_byte,
            0x48000..=0x49FFF => {
                if self.game_selected == 0 {
                    self.rom.get(0x08000 + (p - 0x48000)).copied().unwrap_or(0xFF)
                } else {
                    self.ram_48000[p - 0x48000]
                }
            }
            0x4A000..=0x4FFFF => self.rom.get(p - 0x40000).copied().unwrap_or(0xFF),
            _ => 0xFF,
        }
    }

    #[inline]
    fn write_phys(&mut self, phys: u32, val: u8) {
        if self.is_25pacman_v3 {
            let p = phys as usize;
            match p {
                0x04000..=0x047FF => self.video_ram[p - 0x04000] = val,
                0x04800..=0x05FFF => self.work_ram[p - 0x04800] = val,
                0x06000..=0x06FFF => self.char_gfx_ram[p - 0x06000] = val,
                0x07000..=0x0717F => self.sprite_ram[p - 0x07000] = val,
                0x0A000..=0x0BFFF => self.sprite_gfx_ram[p - 0x0A000] = val,
                0x08000..=0x09FFF | 0x0C000..=0x0FFFF | 0x1C000..=0x1FFFF => {}
                0x00000..=0x3FFFF => self.flash_mode = flash_command(self.flash_mode, p, val),
                _ => {}
            }
            return;
        }
        let p = phys as usize;
        match p {
            0x44000..=0x447FF => self.video_ram[p - 0x44000] = val,
            0x44800..=0x45EFF => {
                self.work_ram[p - 0x44800] = val;
                if (0x45040..=0x4505F).contains(&p) {
                    self.wsg.write_reg(p - 0x45040, val);
                }
            }
            0x45F00..=0x45FFF => self.wsg.write_wave_ram(p - 0x45F00, val),
            0x46000..=0x46FFF => self.char_gfx_ram[p - 0x46000] = val,
            0x47100 => self.galaga_extra_byte = val,
            0x48000..=0x49FFF => {
                if self.game_selected != 0 {
                    let off = p - 0x48000;
                    if off < 0x800 {
                        self.video_ram[off] = val;
                    }
                    self.ram_48000[off] = val;
                }
            }
            0x4C000..=0x4DFFF => self.sprite_gfx_ram[p - 0x4C000] = val,
            0x4E000..=0x4E17F => self.sprite_ram[p - 0x4E000] = val,
            0x4FF00..=0x4FFFF => self.sprite_clut[p - 0x4FF00] = val,
            _ => {}
        }
    }
}

struct PacGalBus<'a> {
    state: &'a mut BoardState,
    allow_internal_irq: bool,
}

impl Z80Bus for PacGalBus<'_> {
    #[inline(always)]
    fn read(&mut self, address: u16, _at: u64) -> u8 {
        let phys = self.state.z180.translate(address);
        self.state.read_phys(phys)
    }

    #[inline(always)]
    fn write(&mut self, address: u16, value: u8, _at: u64) {
        let phys = self.state.z180.translate(address);
        self.state.write_phys(phys, value);
    }

    fn input(&mut self, port: u16, at: u64) -> u8 {
        self.state.z180.sync_timers(at);
        if self.state.z180.is_internal_io(port) {
            return self.state.z180.read_reg((port & 0x3F) as u8);
        }
        match (port & 0xFF) as u8 {
            0x00..=0x7F => 0x00, // Unmapped Z180 internal I/O window (e.g. cold boot ITC check at 0x74)
            0x80 => self.state.port_p1,
            0x81 => self.state.port_p2,
            0x82 => self.state.port_service,
            0x87 => {
                if self.state.is_25pacman_v3 {
                    0xFF
                } else {
                    let bit7 = if self.state.eeprom.out { 0x80 } else { 0x00 };
                    let low = if self.state.is_25pacmano { 0x01 } else { 0x00 };
                    low | bit7
                }
            }
            _ => 0xFF,
        }
    }

    fn output(&mut self, port: u16, value: u8, at: u64) -> u32 {
        self.state.z180.sync_timers(at);
        if self.state.z180.is_internal_io(port) {
            self.state.z180.write_reg((port & 0x3F) as u8, value);
            return 0;
        }
        match (port & 0xFF) as u8 {
            0x82 => {
                self.state.irq_mask = value & 1;
                if self.state.irq_mask == 0 {
                    self.state.z180.ext_int0 = false;
                }
            }
            0x85 => self.state.stars_seed[0] = value,
            0x86 => self.state.stars_seed[1] = value,
            0x87 => {
                if !self.state.is_25pacman_v3 {
                    let cs = (value & 0x20) != 0;
                    let clk = (value & 0x40) != 0;
                    let di = (value & 0x80) != 0;
                    self.state.eeprom.wire(cs, clk, di);
                }
            }
            0x88 => {
                if !self.state.is_25pacman_v3 {
                    let next = value & 1;
                    if self.state.game_selected != next {
                        self.state.game_selected = next;
                        self.state.rebuild_palette();
                    }
                }
            }
            0x89 => self.state.dac_val = value,
            0x8A => self.state.stars_ctrl = value,
            0x8B => self.state.flip = value,
            _ => {}
        }
        0
    }

    fn int(&mut self, at: u64) -> bool {
        self.state.z180.sync_timers(at);
        self.state.z180.int0_active()
            || (self.allow_internal_irq && self.state.z180.internal_irq_pending())
    }

    fn next_interrupt(&mut self, at: u64) -> u64 {
        self.state.z180.sync_timers(at);
        if self.state.z180.int0_active() {
            return at;
        }
        if self.allow_internal_irq { self.state.z180.next_internal_event(at) } else { u64::MAX }
    }

    fn acknowledge(&mut self, at: u64) -> u8 {
        self.state.z180.sync_timers(at);
        self.state.z180.acknowledge(self.allow_internal_irq)
    }
}

/// Namco 20 Year Reunion / 25th Anniversary arcade board driver.
pub struct Namco20PacGalDriver {
    desc: &'static RomSetDesc,
    cpu: Z80Cpu,
    state: BoardState,
    pen_buf: Vec<u16>,
    rgba: Vec<u8>,
    mixer: AudioMixer,
    wsg_buf: Vec<i16>,
    dac_buf: Vec<i16>,
    wsg_accum: u64,
    audio_frac: f64,
    cpu_speed_pct: u32,
}

impl Namco20PacGalDriver {
    /// Creates a new `namco_20pacgal` driver from a loaded ROM set.
    ///
    /// # Errors
    /// Returns an error if the main program ROM region is missing.
    pub fn new(rom_set: &LoadedRomSet, config: &DriverConfig) -> Result<Self, String> {
        let is_25pacman_v3 = rom_set.desc.shortname == "25pacman";
        let is_25pacmano = rom_set.desc.shortname == "25pacmano";
        let rom = if is_25pacman_v3 {
            rom_set
                .region("flash")
                .or_else(|| rom_set.region("maincpu"))
                .ok_or_else(|| "missing flash/maincpu ROM region".to_owned())?
                .to_vec()
        } else {
            rom_set
                .region("maincpu")
                .ok_or_else(|| "missing maincpu ROM region".to_owned())?
                .to_vec()
        };
        let proms = rom_set.region("proms").map(<[u8]>::to_vec).unwrap_or_else(|| vec![0; 0x8000]);
        let sprite_pal_base =
            if rom_set.desc.shortname.starts_with("25pacman") { 0x80 } else { 0x00 };

        let mut wsg = NamcoWsg::new_3voice(&[]);
        wsg.reset(true);

        let mut state = BoardState {
            rom,
            proms,
            is_25pacman_v3,
            is_25pacmano,
            sprite_pal_base,
            z180: Z180Peripherals::new(),
            video_ram: [0; 0x800],
            work_ram: [0; 0x1800],
            char_gfx_ram: [0; 0x1000],
            galaga_extra_byte: 0,
            ram_48000: [0; 0x2000],
            sprite_gfx_ram: [0; 0x2000],
            sprite_ram: [0; 0x180],
            sprite_clut: [0; 0x100],
            stars_seed: [0; 2],
            stars_ctrl: 0,
            flip: 0,
            game_selected: 0,
            irq_mask: 0,
            dac_val: 0x80,
            wsg,
            eeprom: Eeprom93c46::new(),
            flash_mode: FLASH_READ,
            palette_rgba: Vec::new(),
            port_p1: 0xFF,
            port_p2: 0xFF,
            port_service: if is_25pacman_v3 {
                0xFF
            } else if is_25pacmano {
                0x81
            } else {
                0x80
            },
        };
        state.rebuild_palette();

        let mut cpu = Z80Cpu::new_z180();
        cpu.reset();

        Ok(Self {
            desc: rom_set.desc,
            cpu,
            state,
            pen_buf: vec![0; SCREEN_PIXELS],
            rgba: vec![0; SCREEN_PIXELS * 4],
            mixer: AudioMixer::new(DEFAULT_SAMPLE_RATE),
            wsg_buf: Vec::with_capacity(2048),
            dac_buf: Vec::with_capacity(AUDIO_SLICES * 16),
            wsg_accum: 0,
            audio_frac: 0.0,
            cpu_speed_pct: config.cpu_speed_percent.clamp(50, 200),
        })
    }

    fn update_inputs(&mut self, input: &FrameInput) {
        let p1 = input.pads[0];
        let p2 = input.pads[1];
        let mut b1 = 0xFFu8;
        if p1.has(ArcadePad::UP) || input.axes[0][1] > 10_000 {
            b1 &= !0x01;
        }
        if p1.has(ArcadePad::LEFT) || input.axes[0][0] < -10_000 {
            b1 &= !0x02;
        }
        if p1.has(ArcadePad::RIGHT) || input.axes[0][0] > 10_000 {
            b1 &= !0x04;
        }
        if p1.has(ArcadePad::DOWN) || input.axes[0][1] < -10_000 {
            b1 &= !0x08;
        }
        if p2.has(ArcadePad::BTN1) {
            b1 &= !0x10;
        }
        if p1.has(ArcadePad::COIN) {
            b1 &= !0x20;
        }
        if p2.has(ArcadePad::COIN) {
            b1 &= !0x40;
        }
        if p1.has(ArcadePad::BTN1) || input.triggers[0][1] > 64 {
            b1 &= !0x80;
        }
        self.state.port_p1 = b1;

        let mut b2 = 0xFFu8;
        if p2.has(ArcadePad::UP) || input.axes[1][1] > 10_000 {
            b2 &= !0x01;
        }
        if p2.has(ArcadePad::LEFT) || input.axes[1][0] < -10_000 {
            b2 &= !0x02;
        }
        if p2.has(ArcadePad::RIGHT) || input.axes[1][0] > 10_000 {
            b2 &= !0x04;
        }
        if p2.has(ArcadePad::DOWN) || input.axes[1][1] < -10_000 {
            b2 &= !0x08;
        }
        // Right 1P Start (Galaga) mapped to P3 Start or P1 BTN2 so gamepad users can launch both games.
        if input.pads[2].has(ArcadePad::START) || p1.has(ArcadePad::BTN2) {
            b2 &= !0x10;
        }
        if p1.has(ArcadePad::START) {
            b2 &= !0x20;
        }
        if p2.has(ArcadePad::START) {
            b2 &= !0x40;
        }
        if input.pads[3].has(ArcadePad::START) || p2.has(ArcadePad::BTN2) {
            b2 &= !0x80;
        }
        self.state.port_p2 = b2;

        let mut svc = if self.state.is_25pacman_v3 {
            0xFFu8
        } else if self.state.is_25pacmano {
            0x81u8
        } else {
            0x80u8
        };
        if input.service_active || p1.has(ArcadePad::TEST) || p1.has(ArcadePad::SERVICE) {
            svc &= !0x80;
        }
        self.state.port_service = svc;
    }

    fn render_frame(&mut self) {
        self.pen_buf.fill(0);

        // 1. Starfield (LFSR matching 20pacgal_v.cpp)
        if (self.state.stars_ctrl & 0x20) != 0 {
            let mut lfsr = u16::from_le_bytes(self.state.stars_seed);
            let mut feedback = (self.state.stars_ctrl >> 6) & 1;
            let star_seta = 0x3FC0 | (u16::from((self.state.stars_ctrl >> 3) & 1) << 14);
            let star_setb = 0x3FC0 | (u16::from((self.state.stars_ctrl >> 3) & 2) << 14);

            for dst in &mut self.pen_buf {
                let carryout = (((lfsr >> 4) as u8) ^ feedback ^ 1) & 1;
                feedback = (lfsr >> 15) as u8;
                lfsr = (lfsr << 1) | u16::from(carryout);
                let hi = lfsr & 0xFFC0;
                if hi == star_seta || hi == star_setb {
                    *dst = 0x1000 | (lfsr & 0x3F);
                }
            }
        }

        // 2. Character tilemap
        let flip = (self.state.flip & 1) != 0;
        for offs in 0..0x400usize {
            let (ty, tx) = if (offs & 0x3C0) == 0 {
                ((offs & 0x1F) as i32 - 2, (offs >> 5) as i32 + 34)
            } else if (offs & 0x3C0) == 0x3C0 {
                ((offs & 0x1F) as i32 - 2, (offs >> 5) as i32 - 30)
            } else {
                ((offs >> 5) as i32 - 2, (offs & 0x1F) as i32 + 2)
            };
            if !(0..28).contains(&ty) {
                continue;
            }
            let gfx_base = usize::from(self.state.video_ram[offs]) << 4;
            let color_base = u16::from(self.state.video_ram[0x400 | offs] & 0x3F) << 2;
            let base_y = ty << 3;
            let base_x = tx << 3;

            for sy in 0..8usize {
                let py = if flip {
                    (223 - (base_y + sy as i32)) as usize
                } else {
                    (base_y + sy as i32) as usize
                };
                let row_dst = py * SCREEN_W;
                let mut data = u16::from(self.state.char_gfx_ram[gfx_base + sy + 8]) << 8
                    | u16::from(self.state.char_gfx_ram[gfx_base + sy]);
                for sx in 0..8usize {
                    let col = ((data & 0x8000) >> 14) | ((data & 0x0800) >> 11);
                    if col != 0 {
                        let px = if flip {
                            (287 - (base_x + sx as i32)) as usize
                        } else {
                            (base_x + sx as i32) as usize
                        };
                        self.pen_buf[row_dst + px] = (color_base | col) << 4;
                    }
                    if sx == 3 {
                        data <<= 5;
                    } else {
                        data <<= 1;
                    }
                }
            }
        }

        // 3. Hardware sprites (64 entries, drawn back to front)
        const CODE_OFFS: [[u8; 2]; 2] = [[0, 1], [2, 3]];
        for offs in (0..0x80usize).step_by(2).rev() {
            let code = self.state.sprite_ram[offs];
            let color = self.state.sprite_ram[offs + 1];
            let sx = i32::from(self.state.sprite_ram[offs + 0x81]) - 41
                + 0x100 * i32::from(self.state.sprite_ram[offs + 0x101] & 3);
            let mut sy = 256 - i32::from(self.state.sprite_ram[offs + 0x80]) + 1;
            let flags = self.state.sprite_ram[offs + 0x100];
            let mut flip_x = (flags & 0x01) != 0;
            let mut flip_y = (flags & 0x02) != 0;
            let size_x = usize::from((flags >> 2) & 1);
            let size_y = usize::from((flags >> 3) & 1);
            sy -= 16 * (size_y as i32);
            sy = (sy & 0xFF) - 32;

            if self.state.game_selected != 0 && flip {
                flip_x = !flip_x;
                flip_y = !flip_y;
            }

            let pen_base =
                (usize::from(color & 0x1F) << 2) + usize::from(self.state.sprite_pal_base);
            for ty in 0..=size_y {
                for tx in 0..=size_x {
                    let sub_code = code.wrapping_add(
                        CODE_OFFS[ty ^ (size_y * usize::from(flip_y))]
                            [tx ^ (size_x * usize::from(flip_x))],
                    );
                    let base_y = sy + 16 * (ty as i32);
                    let base_x = sx + 16 * (tx as i32);
                    if base_x + 16 <= 0
                        || base_x >= SCREEN_W as i32
                        || base_y + 16 <= 0
                        || base_y >= SCREEN_H as i32
                    {
                        continue;
                    }
                    for row in 0..16usize {
                        let py =
                            if flip_y { base_y + 15 - row as i32 } else { base_y + row as i32 };
                        if !(0..SCREEN_H as i32).contains(&py) {
                            continue;
                        }
                        let raw_off = (usize::from(sub_code & 0x7F) << 6) | (row << 2);
                        let gfx_off = (raw_off & 0x1F83)
                            | ((raw_off & 0x003C) << 1)
                            | ((raw_off & 0x0040) >> 4);
                        let mut bits = u32::from_be_bytes([
                            self.state.sprite_gfx_ram[gfx_off],
                            self.state.sprite_gfx_ram[gfx_off + 1],
                            self.state.sprite_gfx_ram[gfx_off + 2],
                            self.state.sprite_gfx_ram[gfx_off + 3],
                        ]);
                        let row_dst = (py as usize) * SCREEN_W;
                        for col_px in 0..16usize {
                            let px = if flip_x {
                                base_x + 15 - col_px as i32
                            } else {
                                base_x + col_px as i32
                            };
                            if (0..SCREEN_W as i32).contains(&px) {
                                let p = (bits >> 30) as usize;
                                let c =
                                    u16::from(self.state.sprite_clut[(pen_base | p) & 0xFF] & 0x0F);
                                if c != 0 {
                                    let idx = row_dst + px as usize;
                                    self.pen_buf[idx] = (self.pen_buf[idx] & 0x0FF0) | c;
                                }
                            }
                            bits <<= 2;
                        }
                    }
                }
            }
        }

        // 4. Convert pens to RGBA8888
        let pal = self.state.palette_rgba.as_slice();
        let pixels = self.rgba.as_chunks_mut::<4>().0;
        for (dst, &pen) in pixels.iter_mut().zip(self.pen_buf.iter()) {
            let idx = usize::from(pen);
            *dst = if idx < pal.len() { pal[idx] } else { [0, 0, 0, 255] };
        }
    }
}

impl ArcadeDriver for Namco20PacGalDriver {
    fn rom_set(&self) -> &'static RomSetDesc {
        self.desc
    }

    fn hardware_summary(&self) -> String {
        "Z8S180 @ 18.432 MHz + Namco WSG + 8-bit DAC + 93LC46A EEPROM".to_owned()
    }

    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool) {
        self.update_inputs(input);

        let frame_cycles = (CYCLES_PER_FRAME * u64::from(self.cpu_speed_pct)) / 100;
        let (f_start, f_end) = frame::bounds(self.cpu.cycles(), frame_cycles.max(1));

        // Frame starts at VBLANK (MAME parity Rule 2): raise INT0 if unmasked (not at power-on).
        // Z180 does not have the NMOS Z80 LD A,I / interrupt PV-clear quirk.
        if f_start >= 0 && self.state.irq_mask != 0 {
            self.cpu.p = false;
            self.state.z180.ext_int0 = true;
        }

        self.wsg_buf.clear();
        self.dac_buf.clear();

        let exact_samples = f64::from(self.mixer.sample_rate()) / REFRESH_HZ + self.audio_frac;
        let out_frames = exact_samples as usize;
        self.audio_frac = exact_samples - (out_frames as f64);

        let slice_len = (f_end.saturating_sub(self.cpu.cycles())) / (AUDIO_SLICES as u64);
        let mut cursor = self.cpu.cycles();

        for slice in 0..AUDIO_SLICES {
            let target =
                if slice + 1 == AUDIO_SLICES { f_end } else { cursor.saturating_add(slice_len) };
            let prev_cyc = self.cpu.cycles();
            while self.cpu.cycles() < target {
                self.state.z180.sync_timers(self.cpu.cycles());
                if self.cpu.iff1
                    && !self.cpu.ei
                    && !self.state.z180.int0_active()
                    && self.state.z180.internal_irq_pending()
                {
                    // Z180 internal interrupts (PRT0/PRT1) always vector via (I<<8)|(IL&0xE0)|off
                    // regardless of IM (Z180 UM0050), and Z180 does not suffer the NMOS Z80
                    // LD A,I interrupt PV-clear bug.
                    let saved_im = self.cpu.im;
                    self.cpu.p = false;
                    self.cpu.im = 2;
                    {
                        let mut bus =
                            PacGalBus { state: &mut self.state, allow_internal_irq: true };
                        self.cpu.step(&mut bus);
                    }
                    self.cpu.im = saved_im;
                    continue;
                }
                let next_internal = self.state.z180.next_internal_event(self.cpu.cycles());
                if self.state.z180.internal_irq_pending() {
                    let mut bus = PacGalBus { state: &mut self.state, allow_internal_irq: false };
                    self.cpu.step(&mut bus);
                } else {
                    let stop = target.min(next_internal);
                    let mut bus = PacGalBus { state: &mut self.state, allow_internal_irq: false };
                    self.cpu.run(&mut bus, stop);
                }
            }
            let ran = self.cpu.cycles().saturating_sub(prev_cyc);
            self.state.z180.sync_timers(self.cpu.cycles());
            cursor = target;

            if render_audio {
                // Generate WSG samples at 96 kHz and hold DAC sample for this slice.
                self.wsg_accum += ran * WSG_CLOCK_HZ;
                let wsg_ticks = (self.wsg_accum / CPU_CLOCK_HZ) as usize;
                self.wsg_accum %= CPU_CLOCK_HZ;
                let dac_sample = ((i32::from(self.state.dac_val) - 128) * 180) as i16;
                for _ in 0..wsg_ticks {
                    let s = (self.state.wsg.tick_mono() * 64)
                        .clamp(i32::from(i16::MIN), i32::from(i16::MAX))
                        as i16;
                    self.wsg_buf.push(s);
                }
                self.dac_buf.push(dac_sample);
            }
        }

        if render_video {
            self.render_frame();
        }

        if render_audio {
            self.mixer.begin_frame(out_frames);
            self.mixer.mix_resampled_mono(&self.wsg_buf, 144);
            self.mixer.mix_resampled_mono(&self.dac_buf, 128);
            self.mixer.finish_frame(false);
        }
    }

    fn reset(&mut self) {
        self.cpu = Z80Cpu::new_z180();
        self.cpu.reset();
        self.state.z180.reset();
        self.state.video_ram.fill(0);
        self.state.work_ram.fill(0);
        self.state.char_gfx_ram.fill(0);
        self.state.galaga_extra_byte = 0;
        self.state.ram_48000.fill(0);
        self.state.sprite_gfx_ram.fill(0);
        self.state.sprite_ram.fill(0);
        self.state.sprite_clut.fill(0);
        self.state.stars_seed = [0; 2];
        self.state.stars_ctrl = 0;
        self.state.flip = 0;
        self.state.game_selected = 0;
        self.state.irq_mask = 0;
        self.state.dac_val = 0x80;
        self.state.flash_mode = FLASH_READ;
        self.state.wsg.reset(true);
        self.state.rebuild_palette();
        self.mixer.reset();
        self.wsg_accum = 0;
        self.audio_frac = 0.0;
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
        io.section(*b"20PG", 2, |io, ver| {
            self.cpu.state(io);
            self.state.z180.state(io);
            io.bytes(&mut self.state.video_ram);
            io.bytes(&mut self.state.work_ram);
            io.bytes(&mut self.state.char_gfx_ram);
            self.state.galaga_extra_byte.state(io);
            io.bytes(&mut self.state.ram_48000);
            io.bytes(&mut self.state.sprite_gfx_ram);
            io.bytes(&mut self.state.sprite_ram);
            io.bytes(&mut self.state.sprite_clut);
            io.bytes(&mut self.state.stars_seed);
            self.state.stars_ctrl.state(io);
            self.state.flip.state(io);
            self.state.game_selected.state(io);
            self.state.irq_mask.state(io);
            self.state.dac_val.state(io);
            self.state.wsg.state(io);
            self.state.eeprom.state(io);
            if ver >= 2 {
                self.state.flash_mode.state(io);
            } else {
                self.state.flash_mode = FLASH_READ;
            }
            self.wsg_accum.state(io);
            let mut audio_frac_bits = self.audio_frac.to_bits();
            audio_frac_bits.state(io);
            self.audio_frac = f64::from_bits(audio_frac_bits);
            self.mixer.state(io);
            if io.loading() {
                self.state.rebuild_palette();
            }
        });
    }

    fn nvram(&self) -> Option<&[u8]> {
        if self.state.is_25pacman_v3 { None } else { Some(&self.state.eeprom.data) }
    }

    fn load_nvram(&mut self, data: &[u8]) {
        if !self.state.is_25pacman_v3 {
            let n = data.len().min(self.state.eeprom.data.len());
            self.state.eeprom.data[..n].copy_from_slice(&data[..n]);
        }
    }

    fn system_ram(&mut self) -> Option<&mut [u8]> {
        Some(&mut self.state.work_ram)
    }
}
