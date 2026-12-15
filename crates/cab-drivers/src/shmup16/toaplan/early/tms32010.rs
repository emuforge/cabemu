//! Texas Instruments TMS320C10 DSP interpreter and Toaplan DSP host interface.
//!
//! Used by Early Toaplan boards (`twincobr`, `fshark`, `gulfwar2`, `wardner`, and clones)
//! where a TMS320C10 (rebadged as D70011U/D70012U/D70015U/D70016U) acts as a math,
//! collision, and protection coprocessor accessing main CPU RAM through I/O ports 0..=3.
//!
//! Reference (BSD-3-Clause): MAME `mame0289` `src/devices/cpu/tms320c1x/tms320c1x.cpp`
//! (Tony La Porta) and `src/mame/toaplan/toaplan_dsp.cpp` (Darren Olafson, Quench,
//! Stephane Humbert).

use forge_state::{StateIo, Stateful};

/// Program address mask for TMS320C10 (12-bit word address space, 4 KiW).
const ADDR_MASK: u16 = 0x0FFF;

/// Status register bit: Overflow flag (`OV`).
const OV_FLAG: u16 = 0x8000;
/// Status register bit: Overflow saturation mode (`OVM`).
const OVM_FLAG: u16 = 0x4000;
/// Status register bit: Interrupt mask (`INTM`, 1 = masked, 0 = enabled).
const INTM_FLAG: u16 = 0x2000;
/// Status register bit: Auxiliary Register Pointer (`ARP`, 0 = AR0, 1 = AR1).
const ARP_REG: u16 = 0x0100;
/// Status register bit: Data memory Page pointer (`DP`, 0 = page 0, 1 = page 1).
const DP_REG: u16 = 0x0001;
/// Permanently set reserved bits in TMS320C10 `STR`.
const STR_FIXED: u16 = 0x1EFE;

/// External I/O and `BIO` pin interface for [`Tms320c10`].
pub trait Tms320c10Bus {
    /// Reads a 16-bit word from DSP I/O port `port` (`0..=7`).
    fn io_read(&mut self, port: u8) -> u16;

    /// Writes a 16-bit word `value` to DSP I/O port `port` (`0..=7`).
    fn io_write(&mut self, port: u8, value: u16);

    /// Samples the external `/BIO` polled branch line (`true` = asserted / branch taken).
    fn bio_asserted(&self) -> bool;
}

/// Texas Instruments TMS320C10 16-bit fixed-point DSP core.
#[derive(Clone, Debug)]
pub struct Tms320c10 {
    /// Program ROM image (up to `0x800` 16-bit words; `0x600` on original masked parts,
    /// `0x800` on bootleg EPROM/PROM boards).
    rom: Vec<u16>,
    /// Internal data RAM: `0x00..=0x7F` (Page 0) and `0x80..=0x8F` (Page 1), 144 words total.
    ram: [u16; 0x90],
    /// Program counter (word address).
    pc: u16,
    /// Status register (`OV | OVM | INTM | ARP | DP | 0x1EFE`).
    str_reg: u16,
    /// 32-bit accumulator (`ACC`).
    acc: u32,
    /// 32-bit multiplier product register (`P`).
    preg: u32,
    /// 16-bit multiplicand register (`T`).
    treg: u16,
    /// Auxiliary registers `AR0` and `AR1`.
    ar: [u16; 2],
    /// 4-level hardware return/data stack (`stack[3]` is top-of-stack).
    stack: [u16; 4],
    /// Latched pending external interrupt flag (cleared only when serviced).
    intf: bool,
    /// Most recently executed opcode word (used to inhibit IRQ after `MPY`/`MPYK`/`EINT`).
    prev_op: u16,
    /// Total executed instruction cycles (`CLKin / 4`).
    cycles: u64,
}

impl Tms320c10 {
    /// Creates a new TMS320C10 loaded with big-endian 16-bit program words from `rom_bytes`.
    #[must_use]
    pub fn new(rom_bytes: &[u8]) -> Self {
        let words = (rom_bytes.len() / 2).min(0x800);
        let mut rom = Vec::with_capacity(words);
        for i in 0..words {
            rom.push(u16::from_be_bytes([rom_bytes[i * 2], rom_bytes[i * 2 + 1]]));
        }
        let mut cpu = Self {
            rom,
            ram: [0; 0x90],
            pc: 0,
            str_reg: OVM_FLAG | INTM_FLAG | STR_FIXED,
            acc: 0,
            preg: 0,
            treg: 0,
            ar: [0; 2],
            stack: [0; 4],
            intf: false,
            prev_op: 0,
            cycles: 0,
        };
        cpu.reset();
        cpu
    }

    /// Resets the DSP core to power-on state while preserving program ROM.
    pub fn reset(&mut self) {
        self.ram.fill(0);
        self.pc = 0;
        self.acc = 0;
        self.preg = 0;
        self.treg = 0;
        self.ar = [0; 2];
        self.stack = [0; 4];
        self.intf = false;
        self.prev_op = 0;
        self.str_reg = OVM_FLAG | INTM_FLAG | STR_FIXED;
        self.cycles = 0;
    }

    /// Latches the external `INT` input line when `asserted` is `true`.
    #[inline]
    pub fn set_int(&mut self, asserted: bool) {
        if asserted {
            self.intf = true;
        }
    }

    /// Returns total executed DSP instruction cycles.
    #[inline]
    #[must_use]
    pub const fn cycles(&self) -> u64 {
        self.cycles
    }

    /// Returns current program counter (for unit tests and diagnostics).
    #[inline]
    #[must_use]
    pub const fn pc(&self) -> u16 {
        self.pc
    }

    /// Returns current 32-bit accumulator (for unit tests and diagnostics).
    #[inline]
    #[must_use]
    pub const fn acc(&self) -> u32 {
        self.acc
    }

    #[inline]
    fn read_rom(&self, addr: u16) -> u16 {
        let a = usize::from(addr & ADDR_MASK);
        if a < self.rom.len() { self.rom[a] } else { 0 }
    }

    #[inline]
    fn read_ram(&self, addr: u16) -> u16 {
        let a = usize::from(addr & 0xFF);
        if a < self.ram.len() { self.ram[a] } else { 0 }
    }

    #[inline]
    fn write_ram(&mut self, addr: u16, val: u16) {
        let a = usize::from(addr & 0xFF);
        if a < self.ram.len() {
            self.ram[a] = val;
        }
    }

    #[inline]
    fn set_flag(&mut self, flag: u16) {
        self.str_reg |= flag | STR_FIXED;
    }

    #[inline]
    fn clr_flag(&mut self, flag: u16) {
        self.str_reg = (self.str_reg & !flag) | STR_FIXED;
    }

    #[inline]
    const fn arp(&self) -> usize {
        if (self.str_reg & ARP_REG) != 0 { 1 } else { 0 }
    }

    #[inline]
    const fn dp_base(&self) -> u16 {
        if (self.str_reg & DP_REG) != 0 { 0x80 } else { 0x00 }
    }

    #[inline]
    const fn ovm(&self) -> bool {
        (self.str_reg & OVM_FLAG) != 0
    }

    #[inline]
    fn push_stack(&mut self, val: u16) {
        self.stack[0] = self.stack[1];
        self.stack[1] = self.stack[2];
        self.stack[2] = self.stack[3];
        self.stack[3] = val & ADDR_MASK;
    }

    #[inline]
    fn pop_stack(&mut self) -> u16 {
        let data = self.stack[3];
        self.stack[3] = self.stack[2];
        self.stack[2] = self.stack[1];
        self.stack[1] = self.stack[0];
        data & ADDR_MASK
    }

    #[inline]
    fn update_ar(&mut self, op_lo: u8) {
        if (op_lo & 0x30) != 0 {
            let idx = self.arp();
            let mut tmp = self.ar[idx];
            if (op_lo & 0x20) != 0 {
                tmp = tmp.wrapping_add(1);
            }
            if (op_lo & 0x10) != 0 {
                tmp = tmp.wrapping_sub(1);
            }
            self.ar[idx] = (self.ar[idx] & 0xFE00) | (tmp & 0x01FF);
        }
    }

    #[inline]
    fn update_arp(&mut self, op_lo: u8) {
        if (op_lo & 0x08) == 0 {
            if (op_lo & 0x01) != 0 {
                self.set_flag(ARP_REG);
            } else {
                self.clr_flag(ARP_REG);
            }
        }
    }

    #[inline]
    fn effective_addr(&self, op_lo: u8) -> u16 {
        if (op_lo & 0x80) != 0 {
            self.ar[self.arp()] & 0xFF
        } else {
            self.dp_base() | u16::from(op_lo & 0x7F)
        }
    }

    #[inline]
    fn getdata(&mut self, op_lo: u8, shift: u8, signext: bool) -> (u32, u16) {
        let addr = self.effective_addr(op_lo);
        let raw = self.read_ram(addr);
        let base = if signext { (raw as i16) as i32 as u32 } else { u32::from(raw) };
        let val = base.wrapping_shl(u32::from(shift));
        if (op_lo & 0x80) != 0 {
            self.update_ar(op_lo);
            self.update_arp(op_lo);
        }
        (val, addr)
    }

    #[inline]
    fn putdata(&mut self, op_lo: u8, data: u16) {
        let addr = self.effective_addr(op_lo);
        if (op_lo & 0x80) != 0 {
            self.update_ar(op_lo);
            self.update_arp(op_lo);
        }
        self.write_ram(addr, data);
    }

    #[inline]
    fn calc_add_overflow(&mut self, old_acc: u32, addval: u32) {
        if (((!(old_acc ^ addval)) & (old_acc ^ self.acc)) as i32) < 0 {
            self.set_flag(OV_FLAG);
            if self.ovm() {
                self.acc = if (old_acc as i32) < 0 { 0x8000_0000 } else { 0x7FFF_FFFF };
            }
        }
    }

    #[inline]
    fn calc_sub_overflow(&mut self, old_acc: u32, subval: u32) {
        if (((old_acc ^ subval) & (old_acc ^ self.acc)) as i32) < 0 {
            self.set_flag(OV_FLAG);
            if self.ovm() {
                self.acc = if (old_acc as i32) < 0 { 0x8000_0000 } else { 0x7FFF_FFFF };
            }
        }
    }

    /// Executes one TMS320C10 instruction (plus any pending unmasked IRQ) and returns
    /// the number of instruction cycles consumed.
    pub fn step(&mut self, bus: &mut impl Tms320c10Bus) -> u64 {
        let mut cyc: u64 = 0;

        if self.intf {
            let prev_hi = (self.prev_op >> 8) as u8;
            let inhibited = prev_hi == 0x6D || (prev_hi & 0xE0) == 0x80 || self.prev_op == 0x7F82;
            if !inhibited && (self.str_reg & INTM_FLAG) == 0 {
                self.intf = false;
                self.set_flag(INTM_FLAG);
                self.push_stack(self.pc);
                self.pc = 0x0002;
                cyc += 3;
            }
        }

        let op = self.read_rom(self.pc);
        self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
        self.prev_op = op;

        let op_hi = (op >> 8) as u8;
        let op_lo = op as u8;

        cyc += match op_hi {
            // ADD dma, shift (0x00..=0x0F)
            0x00..=0x0F => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, op_hi & 0x0F, true);
                self.acc = self.acc.wrapping_add(val);
                self.calc_add_overflow(old, val);
                1
            }
            // SUB dma, shift (0x10..=0x1F)
            0x10..=0x1F => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, op_hi & 0x0F, true);
                self.acc = self.acc.wrapping_sub(val);
                self.calc_sub_overflow(old, val);
                1
            }
            // LAC dma, shift (0x20..=0x2F)
            0x20..=0x2F => {
                let (val, _) = self.getdata(op_lo, op_hi & 0x0F, true);
                self.acc = val;
                1
            }
            // SAR AR0 / SAR AR1
            0x30 | 0x31 => {
                let ar_idx = usize::from(op_hi & 1);
                let addr = self.effective_addr(op_lo);
                if (op_lo & 0x80) != 0 {
                    self.update_ar(op_lo);
                    self.update_arp(op_lo);
                }
                let val = self.ar[ar_idx];
                self.write_ram(addr, val);
                1
            }
            // LAR AR0 / LAR AR1
            0x38 | 0x39 => {
                let ar_idx = usize::from(op_hi & 1);
                let (val, _) = self.getdata(op_lo, 0, false);
                self.ar[ar_idx] = val as u16;
                1
            }
            // IN dma, PA (0x40..=0x47)
            0x40..=0x47 => {
                let val = bus.io_read(op_hi & 7);
                self.putdata(op_lo, val);
                2
            }
            // OUT dma, PA (0x48..=0x4F)
            0x48..=0x4F => {
                let (val, _) = self.getdata(op_lo, 0, false);
                bus.io_write(op_hi & 7, val as u16);
                2
            }
            // SACL dma
            0x50 => {
                self.putdata(op_lo, self.acc as u16);
                1
            }
            // SACH dma, shift (0x58..=0x5F)
            0x58..=0x5F => {
                let shifted = self.acc.wrapping_shl(u32::from(op_hi & 7));
                self.putdata(op_lo, (shifted >> 16) as u16);
                1
            }
            // ADDH
            0x60 => {
                let old_hi = (self.acc >> 16) as u16;
                let (val, _) = self.getdata(op_lo, 0, false);
                let add_hi = val as u16;
                let mut new_hi = old_hi.wrapping_add(add_hi);
                if (((!(old_hi ^ add_hi)) & (old_hi ^ new_hi)) as i16) < 0 {
                    self.set_flag(OV_FLAG);
                    if self.ovm() {
                        new_hi = if (old_hi as i16) < 0 { 0x8000 } else { 0x7FFF };
                    }
                }
                self.acc = (u32::from(new_hi) << 16) | (self.acc & 0xFFFF);
                1
            }
            // ADDS
            0x61 => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc = self.acc.wrapping_add(val);
                self.calc_add_overflow(old, val);
                1
            }
            // SUBH
            0x62 => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, 16, false);
                self.acc = self.acc.wrapping_sub(val);
                self.calc_sub_overflow(old, val);
                1
            }
            // SUBS
            0x63 => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc = self.acc.wrapping_sub(val);
                self.calc_sub_overflow(old, val);
                1
            }
            // SUBC
            0x64 => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, 15, false);
                let diff = self.acc.wrapping_sub(val);
                if (((old ^ val) & (old ^ diff)) as i32) < 0 {
                    self.set_flag(OV_FLAG);
                }
                if (diff as i32) >= 0 {
                    self.acc = diff.wrapping_shl(1).wrapping_add(1);
                } else {
                    self.acc = self.acc.wrapping_shl(1);
                }
                1
            }
            // ZALH
            0x65 => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc = (val & 0xFFFF) << 16;
                1
            }
            // ZALS
            0x66 => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc = val & 0xFFFF;
                1
            }
            // TBLR
            0x67 => {
                let rom_val = self.read_rom(self.acc as u16);
                self.putdata(op_lo, rom_val);
                self.stack[0] = self.stack[1];
                3
            }
            // MAR / LARP
            0x68 => {
                if (op_lo & 0x80) != 0 {
                    self.update_ar(op_lo);
                    self.update_arp(op_lo);
                }
                1
            }
            // DMOV
            0x69 => {
                let (val, addr) = self.getdata(op_lo, 0, false);
                self.write_ram(addr.wrapping_add(1), val as u16);
                1
            }
            // LT
            0x6A => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.treg = val as u16;
                1
            }
            // LTD
            0x6B => {
                let old = self.acc;
                let (val, addr) = self.getdata(op_lo, 0, false);
                self.treg = val as u16;
                self.write_ram(addr.wrapping_add(1), val as u16);
                self.acc = self.acc.wrapping_add(self.preg);
                self.calc_add_overflow(old, self.preg);
                1
            }
            // LTA
            0x6C => {
                let old = self.acc;
                let (val, _) = self.getdata(op_lo, 0, false);
                self.treg = val as u16;
                self.acc = self.acc.wrapping_add(self.preg);
                self.calc_add_overflow(old, self.preg);
                1
            }
            // MPY
            0x6D => {
                let (val, _) = self.getdata(op_lo, 0, false);
                let prod = (i32::from(val as i16) * i32::from(self.treg as i16)) as u32;
                self.preg = if prod == 0x4000_0000 { 0xC000_0000 } else { prod };
                1
            }
            // LDPK
            0x6E => {
                if (op_lo & 1) != 0 {
                    self.set_flag(DP_REG);
                } else {
                    self.clr_flag(DP_REG);
                }
                1
            }
            // LDP
            0x6F => {
                let (val, _) = self.getdata(op_lo, 0, false);
                if (val & 1) != 0 {
                    self.set_flag(DP_REG);
                } else {
                    self.clr_flag(DP_REG);
                }
                1
            }
            // LARK AR0 / AR1
            0x70 => {
                self.ar[0] = u16::from(op_lo);
                1
            }
            0x71 => {
                self.ar[1] = u16::from(op_lo);
                1
            }
            // XOR
            0x78 => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc ^= val & 0xFFFF;
                1
            }
            // AND
            0x79 => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc &= val;
                1
            }
            // OR
            0x7A => {
                let (val, _) = self.getdata(op_lo, 0, false);
                self.acc |= val & 0xFFFF;
                1
            }
            // LST
            0x7B => {
                let eff_lo = if (op_lo & 0x80) != 0 { op_lo | 0x08 } else { op_lo };
                let (val, _) = self.getdata(eff_lo, 0, false);
                let loaded = (val as u16) & !INTM_FLAG;
                self.str_reg = (self.str_reg & INTM_FLAG) | loaded | STR_FIXED;
                1
            }
            // SST
            0x7C => {
                let addr = if (op_lo & 0x80) != 0 {
                    self.ar[self.arp()] & 0xFF
                } else {
                    0x80 | u16::from(op_lo & 0x7F)
                };
                if (op_lo & 0x80) != 0 {
                    self.update_ar(op_lo);
                }
                self.write_ram(addr, self.str_reg);
                1
            }
            // TBLW (program RAM write; no-op on masked ROM)
            0x7D => {
                let _ = self.getdata(op_lo, 0, false);
                self.stack[0] = self.stack[1];
                3
            }
            // LACK
            0x7E => {
                self.acc = u32::from(op_lo);
                1
            }
            // 0x7Fxx single-word group
            0x7F => self.exec_7f(op_lo),
            // MPYK (0x80..=0x9F)
            0x80..=0x9F => {
                let imm = ((op << 3) as i16) >> 3;
                self.preg = (i32::from(self.treg as i16) * i32::from(imm)) as u32;
                1
            }
            // BANZ
            0xF4 => {
                let idx = self.arp();
                let taken = (self.ar[idx] & 0x01FF) != 0;
                if taken {
                    self.pc = self.read_rom(self.pc) & ADDR_MASK;
                } else {
                    self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
                }
                let dec = self.ar[idx].wrapping_sub(1);
                self.ar[idx] = (self.ar[idx] & 0xFE00) | (dec & 0x01FF);
                if taken { 2 } else { 1 }
            }
            // BV
            0xF5 => {
                if (self.str_reg & OV_FLAG) != 0 {
                    self.clr_flag(OV_FLAG);
                    self.pc = self.read_rom(self.pc) & ADDR_MASK;
                    2
                } else {
                    self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
                    1
                }
            }
            // BIOZ
            0xF6 => {
                if bus.bio_asserted() {
                    self.pc = self.read_rom(self.pc) & ADDR_MASK;
                    2
                } else {
                    self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
                    1
                }
            }
            // CALL
            0xF8 => {
                let target = self.read_rom(self.pc) & ADDR_MASK;
                self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
                self.push_stack(self.pc);
                self.pc = target;
                2
            }
            // B (unconditional branch)
            0xF9 => {
                self.pc = self.read_rom(self.pc) & ADDR_MASK;
                2
            }
            // BLZ
            0xFA => self.branch_cond((self.acc as i32) < 0),
            // BLEZ
            0xFB => self.branch_cond((self.acc as i32) <= 0),
            // BGZ
            0xFC => self.branch_cond((self.acc as i32) > 0),
            // BGEZ
            0xFD => self.branch_cond((self.acc as i32) >= 0),
            // BNZ
            0xFE => self.branch_cond(self.acc != 0),
            // BZ
            0xFF => self.branch_cond(self.acc == 0),
            // Illegal / unimplemented opcode: advance 1 cycle to prevent livelock.
            _ => 1,
        };

        self.cycles = self.cycles.wrapping_add(cyc);
        cyc
    }

    #[inline]
    fn branch_cond(&mut self, cond: bool) -> u64 {
        if cond {
            self.pc = self.read_rom(self.pc) & ADDR_MASK;
            2
        } else {
            self.pc = self.pc.wrapping_add(1) & ADDR_MASK;
            1
        }
    }

    fn exec_7f(&mut self, op_lo: u8) -> u64 {
        match op_lo & 0x1F {
            // NOP
            0x00 => 1,
            // DINT
            0x01 => {
                self.set_flag(INTM_FLAG);
                1
            }
            // EINT
            0x02 => {
                self.clr_flag(INTM_FLAG);
                1
            }
            // ABS
            0x08 => {
                if (self.acc as i32) < 0 {
                    self.acc = self.acc.wrapping_neg();
                    if self.ovm() && self.acc == 0x8000_0000 {
                        self.acc = 0x7FFF_FFFF;
                    }
                }
                1
            }
            // ZAC
            0x09 => {
                self.acc = 0;
                1
            }
            // ROVM
            0x0A => {
                self.clr_flag(OVM_FLAG);
                1
            }
            // SOVM
            0x0B => {
                self.set_flag(OVM_FLAG);
                1
            }
            // CALA
            0x0C => {
                self.push_stack(self.pc);
                self.pc = (self.acc as u16) & ADDR_MASK;
                2
            }
            // RET
            0x0D => {
                self.pc = self.pop_stack();
                2
            }
            // PAC
            0x0E => {
                self.acc = self.preg;
                1
            }
            // APAC
            0x0F => {
                let old = self.acc;
                self.acc = self.acc.wrapping_add(self.preg);
                self.calc_add_overflow(old, self.preg);
                1
            }
            // SPAC
            0x10 => {
                let old = self.acc;
                self.acc = self.acc.wrapping_sub(self.preg);
                self.calc_sub_overflow(old, self.preg);
                1
            }
            // PUSH
            0x1C => {
                self.push_stack(self.acc as u16);
                2
            }
            // POP
            0x1D => {
                self.acc = u32::from(self.pop_stack());
                2
            }
            _ => 1,
        }
    }
}

impl Stateful for Tms320c10 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T320", 1, |io, _| {
            for word in &mut self.ram {
                word.state(io);
            }
            self.pc.state(io);
            self.str_reg.state(io);
            self.acc.state(io);
            self.preg.state(io);
            self.treg.state(io);
            self.ar.state(io);
            self.stack.state(io);
            self.intf.state(io);
            self.prev_op.state(io);
            self.cycles.state(io);
        });
    }
}

/// Host memory callbacks wired to a [`ToaplanDsp`] instance.
pub trait ToaplanDspHost {
    /// Decodes the 16-bit address-select word written to DSP I/O port 0 into `(seg, addr)`.
    fn dsp_decode_addr(&self, data: u16) -> (u32, u32);

    /// Reads a 16-bit word from main CPU RAM at `(seg, addr)`.
    fn dsp_host_read(&mut self, seg: u32, addr: u32) -> u16;

    /// Writes a 16-bit word to main CPU RAM at `(seg, addr)` and returns `true` when the
    /// completion sentinel (`addr < 3 && data == 0` in main work RAM) was written.
    fn dsp_host_write(&mut self, seg: u32, addr: u32, data: u16) -> bool;

    /// Asserts (`true`) or clears (`false`) the host CPU `HALT` line.
    fn dsp_set_host_halt(&mut self, halted: bool);
}

/// Internal host-interface latches for [`ToaplanDsp`].
#[derive(Clone, Debug)]
pub struct ToaplanDspIface {
    /// `true` while host has enabled the DSP via `dsp_int_w(true)`.
    pub dsp_on: bool,
    /// Current level of the DSP `/BIO` input pin (`true` = asserted).
    pub dsp_bio: bool,
    /// `true` after the DSP writes the completion sentinel and before `dsp_bio_w(0)`.
    pub dsp_execute: bool,
    /// Current host RAM segment selected via DSP port 0.
    pub main_ram_seg: u32,
    /// Current host RAM byte offset selected via DSP port 0.
    pub dsp_addr_w: u32,
    /// Whether `fsharkbt`'s extra i8741 MCU stub is mapped on DSP port 2.
    pub fsharkbt_mode: bool,
    /// Alternating counter for `fsharkbt` port 2 reads.
    pub fsharkbt_8741: i32,
}

/// Toaplan TMS320C10 DSP wrapper (`toaplan_dsp.cpp`) shared by Twin Cobra, Flying Shark,
/// Gulf War II, and Wardner.
#[derive(Clone, Debug)]
pub struct ToaplanDsp {
    /// Underlying TMS320C10 DSP core.
    pub cpu: Tms320c10,
    /// Host-interface latches and BIO handshake state.
    pub iface: ToaplanDspIface,
}

impl ToaplanDsp {
    /// Creates a new Toaplan DSP unit from raw big-endian TMS320C10 ROM bytes.
    #[must_use]
    pub fn new(rom_bytes: &[u8], fsharkbt_mode: bool) -> Self {
        Self {
            cpu: Tms320c10::new(rom_bytes),
            iface: ToaplanDspIface {
                dsp_on: false,
                dsp_bio: false,
                dsp_execute: false,
                main_ram_seg: 0,
                dsp_addr_w: 0,
                fsharkbt_mode,
                fsharkbt_8741: -1,
            },
        }
    }

    /// Resets the DSP and host interface state.
    pub fn reset(&mut self) {
        self.cpu.reset();
        self.iface.dsp_on = false;
        self.iface.dsp_bio = false;
        self.iface.dsp_execute = false;
        self.iface.main_ram_seg = 0;
        self.iface.dsp_addr_w = 0;
        self.iface.fsharkbt_8741 = -1;
    }

    /// Returns `true` while the DSP is enabled by the host latch.
    #[inline]
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.iface.dsp_on
    }

    /// Host latch write controlling DSP execution and host CPU halt (`toaplan_dsp::dsp_int_w`).
    pub fn dsp_int_w(&mut self, enable: bool, host: &mut impl ToaplanDspHost) {
        self.iface.dsp_on = enable;
        if enable {
            self.cpu.set_int(true);
            host.dsp_set_host_halt(true);
        } else {
            self.cpu.set_int(false);
        }
    }

    /// Runs up to `budget_cycles` of TMS320C10 instructions when enabled, yielding early if
    /// the DSP signals completion and unhalts the host CPU.
    pub fn run_cycles(&mut self, budget_cycles: u64, host: &mut impl ToaplanDspHost) -> u64 {
        if !self.iface.dsp_on {
            return 0;
        }
        let mut ran = 0u64;
        let mut bus = DspBusAdapter { iface: &mut self.iface, host, host_resumed: false };
        while ran < budget_cycles && bus.iface.dsp_on && !bus.host_resumed {
            ran += self.cpu.step(&mut bus);
        }
        ran
    }
}

impl Stateful for ToaplanDsp {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"TDSP", 1, |io, _| {
            self.cpu.state(io);
            self.iface.dsp_on.state(io);
            self.iface.dsp_bio.state(io);
            self.iface.dsp_execute.state(io);
            self.iface.main_ram_seg.state(io);
            self.iface.dsp_addr_w.state(io);
            self.iface.fsharkbt_mode.state(io);
            self.iface.fsharkbt_8741.state(io);
        });
    }
}

struct DspBusAdapter<'a, H: ToaplanDspHost> {
    iface: &'a mut ToaplanDspIface,
    host: &'a mut H,
    host_resumed: bool,
}

impl<H: ToaplanDspHost> Tms320c10Bus for DspBusAdapter<'_, H> {
    fn io_read(&mut self, port: u8) -> u16 {
        match port {
            1 => self.host.dsp_host_read(self.iface.main_ram_seg, self.iface.dsp_addr_w),
            2 if self.iface.fsharkbt_mode => {
                self.iface.fsharkbt_8741 = self.iface.fsharkbt_8741.wrapping_add(1);
                (self.iface.fsharkbt_8741 & 1) as u16
            }
            _ => 0,
        }
    }

    fn io_write(&mut self, port: u8, value: u16) {
        match port {
            0 => {
                let (seg, addr) = self.host.dsp_decode_addr(value);
                self.iface.main_ram_seg = seg;
                self.iface.dsp_addr_w = addr;
            }
            1 => {
                self.iface.dsp_execute =
                    self.host.dsp_host_write(self.iface.main_ram_seg, self.iface.dsp_addr_w, value);
            }
            3 => {
                if (value & 0x8000) != 0 {
                    self.iface.dsp_bio = false;
                }
                if value == 0 {
                    if self.iface.dsp_execute {
                        self.host.dsp_set_host_halt(false);
                        self.iface.dsp_execute = false;
                        self.host_resumed = true;
                    }
                    self.iface.dsp_bio = true;
                }
            }
            _ => {}
        }
    }

    fn bio_asserted(&self) -> bool {
        self.iface.dsp_bio
    }
}
