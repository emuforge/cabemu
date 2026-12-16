//! Clean-room Texas Instruments TMS320C10 16-bit DSP interpreter for `demonwld`
//! (`toaplan_dsp`), written from the public TI *TMS32010 User's Guide* (SPRU001B).

use forge_state::{StateIo, Stateful};

use crate::shmup16::toaplan::state_u16_slice;

/// External I/O and control bus attached to the TMS320C10 DSP.
pub trait Tms32010Bus {
    /// Reads a 16-bit word from I/O port `port` (`0..=7`).
    fn io_read(&mut self, port: u8) -> u16;
    /// Writes a 16-bit word to I/O port `port` (`0..=7`).
    fn io_write(&mut self, port: u8, data: u16);
    /// Returns `true` when the `/BIO` pin is active (low).
    fn bio(&self) -> bool;
}

/// Texas Instruments TMS320C10 16-bit Harvard DSP core.
#[derive(Clone, Debug)]
pub struct Tms32010 {
    /// 12-bit program counter (`0x000..=0xFFF`).
    pub pc: u16,
    /// 4-level hardware return stack.
    pub stack: [u16; 4],
    /// 32-bit accumulator.
    pub acc: i32,
    /// 32-bit multiplier product register.
    pub p: i32,
    /// 16-bit multiplicand register.
    pub t: u16,
    /// Auxiliary registers `AR0` and `AR1`.
    pub ar: [u16; 2],
    /// Auxiliary register pointer (`0` or `1`).
    pub arp: u8,
    /// Data page pointer (`0` or `1`).
    pub dp: u8,
    /// Overflow flag (`OV`).
    pub ov: bool,
    /// Overflow saturation mode (`OVM`).
    pub ovm: bool,
    /// Interrupt mask (`INTM`: `true` = disabled).
    pub intm: bool,
    /// Pending external `INT` line.
    pub irq_pending: bool,
    /// Halted flag (controlled by host `dsp_int_w`).
    pub halted: bool,
    /// Internal 144 x 16-bit data RAM (`0x00..=0x8F`).
    pub ram: [u16; 144],
    /// Program ROM (up to 4096 x 16-bit words).
    pub rom: Vec<u16>,
    /// Executed instruction cycles.
    pub cycles: u64,
}

impl Tms32010 {
    /// Creates a TMS320C10 core from big-endian program ROM bytes.
    #[must_use]
    pub fn new(rom_bytes: &[u8]) -> Self {
        let mut rom = vec![0u16; 0x1000];
        for (i, chunk) in rom_bytes.as_chunks::<2>().0.iter().take(0x1000).enumerate() {
            rom[i] = u16::from_be_bytes(*chunk);
        }
        Self {
            pc: 0,
            stack: [0; 4],
            acc: 0,
            p: 0,
            t: 0,
            ar: [0; 2],
            arp: 0,
            dp: 0,
            ov: false,
            ovm: false,
            intm: true,
            irq_pending: false,
            halted: true,
            ram: [0; 144],
            rom,
            cycles: 0,
        }
    }

    /// Resets the DSP to power-on state (`PC = 0`, `INTM = 1`, `OVM = 0`).
    pub fn reset(&mut self) {
        self.pc = 0;
        self.stack = [0; 4];
        self.acc = 0;
        self.p = 0;
        self.t = 0;
        self.ar = [0; 2];
        self.arp = 0;
        self.dp = 0;
        self.ov = false;
        self.ovm = false;
        self.intm = true;
        self.irq_pending = false;
        self.halted = true;
        self.ram.fill(0);
    }

    #[inline]
    fn push(&mut self, val: u16) {
        self.stack[3] = self.stack[2];
        self.stack[2] = self.stack[1];
        self.stack[1] = self.stack[0];
        self.stack[0] = val & 0x0FFF;
    }

    #[inline]
    fn pop(&mut self) -> u16 {
        let v = self.stack[0];
        self.stack[0] = self.stack[1];
        self.stack[1] = self.stack[2];
        self.stack[2] = self.stack[3];
        v
    }

    #[inline]
    fn fetch(&mut self) -> u16 {
        let op = self.rom[usize::from(self.pc & 0x0FFF)];
        self.pc = self.pc.wrapping_add(1) & 0x0FFF;
        op
    }

    #[inline]
    fn data_addr(&mut self, op: u16) -> usize {
        if (op & 0x80) == 0 {
            // Direct addressing: DP (1 bit) + 7-bit offset.
            let addr = (usize::from(self.dp) << 7) | usize::from(op & 0x7F);
            if addr < 144 { addr } else { addr & 0x7F }
        } else {
            // Indirect addressing through AR[ARP].
            let cur = usize::from(self.arp & 1);
            let addr = usize::from(self.ar[cur] & 0xFF);
            if (op & 0x20) != 0 {
                self.ar[cur] = self.ar[cur].wrapping_add(1);
            } else if (op & 0x10) != 0 {
                self.ar[cur] = self.ar[cur].wrapping_sub(1);
            }
            if (op & 0x08) == 0 {
                self.arp = (op & 1) as u8;
            }
            if addr < 144 { addr } else { addr & 0x7F }
        }
    }

    #[inline]
    fn read_mem(&mut self, op: u16) -> u16 {
        let addr = self.data_addr(op);
        self.ram[addr]
    }

    #[inline]
    fn write_mem(&mut self, op: u16, val: u16) {
        let addr = self.data_addr(op);
        self.ram[addr] = val;
    }

    #[inline]
    fn add_acc(&mut self, val: i32) {
        let sum = i64::from(self.acc) + i64::from(val);
        if sum > i64::from(i32::MAX) {
            self.ov = true;
            self.acc = if self.ovm { i32::MAX } else { sum as i32 };
        } else if sum < i64::from(i32::MIN) {
            self.ov = true;
            self.acc = if self.ovm { i32::MIN } else { sum as i32 };
        } else {
            self.acc = sum as i32;
        }
    }

    #[inline]
    fn sub_acc(&mut self, val: i32) {
        let diff = i64::from(self.acc) - i64::from(val);
        if diff > i64::from(i32::MAX) {
            self.ov = true;
            self.acc = if self.ovm { i32::MAX } else { diff as i32 };
        } else if diff < i64::from(i32::MIN) {
            self.ov = true;
            self.acc = if self.ovm { i32::MIN } else { diff as i32 };
        } else {
            self.acc = diff as i32;
        }
    }

    /// Executes one TMS320C10 instruction and returns its cycle cost (in 4-clock instruction cycles).
    pub fn step(&mut self, bus: &mut impl Tms32010Bus) -> u32 {
        if self.halted {
            return 1;
        }
        if self.irq_pending && !self.intm {
            self.irq_pending = false;
            self.intm = true;
            let ret = self.pc;
            self.push(ret);
            self.pc = 0x0002;
            self.cycles += 2;
            return 2;
        }

        let op = self.fetch();
        let hi = (op >> 8) as u8;
        let mut cyc = 1u32;

        match hi {
            0x00..=0x0F => {
                // ADD dma, shift
                let shift = (op >> 8) & 0x0F;
                let v = i32::from(self.read_mem(op) as i16) << shift;
                self.add_acc(v);
            }
            0x10..=0x1F => {
                // SUB dma, shift
                let shift = (op >> 8) & 0x0F;
                let v = i32::from(self.read_mem(op) as i16) << shift;
                self.sub_acc(v);
            }
            0x20..=0x2F => {
                // LAC dma, shift
                let shift = (op >> 8) & 0x0F;
                self.acc = i32::from(self.read_mem(op) as i16) << shift;
            }
            0x30 | 0x31 => {
                // SAR ARn, dma
                let n = usize::from(hi & 1);
                let val = self.ar[n];
                self.write_mem(op, val);
            }
            0x38 | 0x39 => {
                // LAR ARn, dma
                let n = usize::from(hi & 1);
                self.ar[n] = self.read_mem(op);
            }
            0x40..=0x47 => {
                // IN dma, PA
                let port = ((op >> 8) & 7) as u8;
                let val = bus.io_read(port);
                self.write_mem(op, val);
                cyc = 2;
            }
            0x48..=0x4F => {
                // OUT dma, PA
                let port = ((op >> 8) & 7) as u8;
                let val = self.read_mem(op);
                bus.io_write(port, val);
                cyc = 2;
            }
            0x50 => {
                // SACL dma
                let val = (self.acc & 0xFFFF) as u16;
                self.write_mem(op, val);
            }
            0x58..=0x5F => {
                // SACH dma, shift (0, 1, 4)
                let shift = (op >> 8) & 7;
                let val = ((self.acc << shift) >> 16) as u16;
                self.write_mem(op, val);
            }
            0x60 => {
                // ADDH dma
                let v = i32::from(self.read_mem(op)) << 16;
                self.add_acc(v);
            }
            0x61 => {
                // ADDS dma (zero-extended 16-bit)
                let v = i32::from(self.read_mem(op));
                self.add_acc(v);
            }
            0x62 => {
                // SUBH dma
                let v = i32::from(self.read_mem(op)) << 16;
                self.sub_acc(v);
            }
            0x63 => {
                // SUBS dma
                let v = i32::from(self.read_mem(op));
                self.sub_acc(v);
            }
            0x64 => {
                // SUBC dma (conditional subtract for division)
                let v = i32::from(self.read_mem(op) as i16) << 15;
                let diff = i64::from(self.acc) - i64::from(v);
                if diff >= 0 {
                    self.acc = ((diff as i32) << 1) | 1;
                } else {
                    self.acc <<= 1;
                }
            }
            0x65 => {
                // ZALH dma
                self.acc = i32::from(self.read_mem(op)) << 16;
            }
            0x66 => {
                // ZALS dma
                self.acc = i32::from(self.read_mem(op));
            }
            0x67 => {
                // TBLR dma
                let addr = usize::from((self.acc & 0x0FFF) as u16);
                let val = self.rom[addr];
                self.write_mem(op, val);
                cyc = 3;
            }
            0x68 => {
                // MAR dma (modify AR/ARP only)
                let _ = self.data_addr(op);
            }
            0x69 => {
                // DMOV dma
                let addr = self.data_addr(op);
                if addr + 1 < 144 {
                    self.ram[addr + 1] = self.ram[addr];
                }
            }
            0x6A => {
                // LT dma
                self.t = self.read_mem(op);
            }
            0x6B => {
                // LTD dma
                let addr = self.data_addr(op);
                self.t = self.ram[addr];
                if addr + 1 < 144 {
                    self.ram[addr + 1] = self.ram[addr];
                }
                self.add_acc(self.p);
            }
            0x6C => {
                // LTA dma
                self.t = self.read_mem(op);
                self.add_acc(self.p);
            }
            0x6D => {
                // MPY dma
                let v = i32::from(self.read_mem(op) as i16);
                self.p = i32::from(self.t as i16).wrapping_mul(v);
            }
            0x6E => {
                // LDPK
                self.dp = (op & 1) as u8;
            }
            0x6F => {
                // LDP dma
                self.dp = (self.read_mem(op) & 1) as u8;
            }
            0x70 => {
                // LARK AR0, k
                self.ar[0] = op & 0xFF;
            }
            0x71 => {
                // LARK AR1, k
                self.ar[1] = op & 0xFF;
            }
            0x78 => {
                // XOR dma
                let v = i32::from(self.read_mem(op));
                self.acc ^= v;
            }
            0x79 => {
                // AND dma
                let v = i32::from(self.read_mem(op));
                self.acc = (self.acc & 0xFFFF_0000u32 as i32) | ((self.acc & 0xFFFF) & v);
            }
            0x7A => {
                // OR dma
                let v = i32::from(self.read_mem(op));
                self.acc |= v;
            }
            0x7B => {
                // LST dma (load status)
                let v = self.read_mem(op);
                self.ov = (v & 0x8000) != 0;
                self.ovm = (v & 0x4000) != 0;
                self.intm = (v & 0x2000) != 0;
                self.arp = ((v >> 8) & 1) as u8;
                self.dp = (v & 1) as u8;
            }
            0x7C => {
                // SST dma (store status)
                let st = (u16::from(self.ov) << 15)
                    | (u16::from(self.ovm) << 14)
                    | (u16::from(self.intm) << 13)
                    | 0x1EFC
                    | (u16::from(self.arp & 1) << 8)
                    | u16::from(self.dp & 1);
                self.write_mem(op, st);
            }
            0x7D => {
                // TBLW dma (ignore write to ROM)
                let _ = self.read_mem(op);
                cyc = 3;
            }
            0x7E => {
                // LACK k
                self.acc = i32::from(op & 0xFF);
            }
            0x7F => {
                // Miscellaneous single-word instructions
                match op & 0xFF {
                    0x80 => {}                 // NOP
                    0x81 => self.intm = true,  // DINT
                    0x82 => self.intm = false, // EINT
                    0x88 => {
                        // ABS
                        if self.acc == i32::MIN {
                            self.ov = true;
                            if self.ovm {
                                self.acc = i32::MAX;
                            }
                        } else if self.acc < 0 {
                            self.acc = -self.acc;
                        }
                    }
                    0x89 => self.acc = 0,     // ZAC
                    0x8A => self.ovm = false, // ROVM
                    0x8B => self.ovm = true,  // SOVM
                    0x8C => {
                        // CALA
                        let ret = self.pc;
                        self.push(ret);
                        self.pc = (self.acc & 0x0FFF) as u16;
                        cyc = 2;
                    }
                    0x8D => {
                        // RET
                        self.pc = self.pop();
                        cyc = 2;
                    }
                    0x8E => self.acc = self.p,    // PAC
                    0x8F => self.add_acc(self.p), // APAC
                    0x90 => self.sub_acc(self.p), // SPAC
                    0x9C => {
                        // PUSH
                        let v = (self.acc & 0x0FFF) as u16;
                        self.push(v);
                        cyc = 2;
                    }
                    0x9D => {
                        // POP
                        self.acc = i32::from(self.pop());
                        cyc = 2;
                    }
                    _ => {}
                }
            }
            0x80..=0x9F => {
                // MPYK k (13-bit signed immediate)
                let raw = (op & 0x1FFF) as i16;
                let imm = (raw << 3) >> 3;
                self.p = i32::from(self.t as i16).wrapping_mul(i32::from(imm));
            }
            0xF4..=0xFF => {
                let target = self.fetch() & 0x0FFF;
                let taken = match hi {
                    0xF4 => {
                        // BANZ
                        let cur = usize::from(self.arp & 1);
                        let nz = self.ar[cur] != 0;
                        let _ = self.data_addr(op);
                        nz
                    }
                    0xF5 => {
                        // BV
                        let was_ov = self.ov;
                        self.ov = false;
                        was_ov
                    }
                    0xF6 => bus.bio(), // BIOZ
                    0xF8 => {
                        // CALL
                        let ret = self.pc;
                        self.push(ret);
                        true
                    }
                    0xF9 => true,          // B
                    0xFA => self.acc < 0,  // BLZ
                    0xFB => self.acc <= 0, // BLEZ
                    0xFC => self.acc > 0,  // BGZ
                    0xFD => self.acc >= 0, // BGEZ
                    0xFE => self.acc != 0, // BNZ
                    0xFF => self.acc == 0, // BZ
                    _ => false,
                };
                if taken {
                    self.pc = target;
                }
                cyc = 2;
            }
            _ => {}
        }

        self.cycles += u64::from(cyc);
        cyc
    }
}

impl Stateful for Tms32010 {
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"T320", 1, |io, _| {
            self.pc.state(io);
            state_u16_slice(io, &mut self.stack);
            self.acc.state(io);
            self.p.state(io);
            self.t.state(io);
            state_u16_slice(io, &mut self.ar);
            self.arp.state(io);
            self.dp.state(io);
            self.ov.state(io);
            self.ovm.state(io);
            self.intm.state(io);
            self.irq_pending.state(io);
            self.halted.state(io);
            state_u16_slice(io, &mut self.ram);
            self.cycles.state(io);
        });
    }
}
