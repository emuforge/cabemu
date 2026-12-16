//! IGS027A (`55857E` / `55857F` / `55857G`) ARM7TDMI coprocessor subsystem for IGS PGM.
//!
//! Derived from audited MAME `mame0289` (`src/mame/igs/pgmprot_igs027a_type1.cpp`,
//! `src/mame/igs/pgmprot_igs027a_type2.cpp`, `src/mame/igs/pgmprot_igs027a_type3.cpp`,
//! BSD-3-Clause), executed on `forge-arm7tdmi`.

use forge_arm7tdmi::{
    ARM_LR, ARM_PC, Arm7Tdmi, ArmBus, BASE_FIQ, ExecutionMode, PrivilegeMode, Psr, WORD_SIZE_ARM,
};
use forge_state::{StateIo, Stateful};

use crate::igs::pgm_manifest::{Type1ArmSub, Type2ArmSub, Type3ArmSub};
use crate::igs::pgm_prot::remap_kovshp_command;

/// ARM7 coprocessor hardware type (chip family and memory map).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PgmArmKind {
    /// `55857E` Type 1 (`photoy2k`, `kovsh`, `kovshp`, bootlegs).
    Type1(Type1ArmSub),
    /// `55857F` Type 2 (`kov2`, `kov2p`, `martmast`, `ddp2`, `dw2001`, `dwpc`).
    Type2(Type2ArmSub),
    /// `55857G` Type 3 (`dmnfrnt`, `theglad`, `svg`, `killbldp`, `happy6`).
    Type3(Type3ArmSub),
}

/// Active code region selector for [`ArmBus::fetch32`] / [`ArmBus::fetch16`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ActiveRegion {
    InternalRom,
    ExternalRom,
    InternalRam,
    ArmRam,
    ShareRam,
    Null,
}

/// Mutable ARM7 bus state separated from [`Arm7Tdmi`] so `ArmBus` can be implemented cleanly.
#[derive(Clone, Debug)]
struct ArmState {
    kind: PgmArmKind,
    /// Optional region override (`0xFF` = native / untouched).
    region_hack: u8,
    /// Internal 16 KiB ARM ROM (`0x0000_0000..=0x0000_3FFF`, little-endian).
    internal_rom: Vec<u8>,
    /// External ARM ROM (`0x0800_0000..`, little-endian 32-bit words).
    external_rom: Vec<u32>,
    /// On-chip 1 KiB RAM (`0x1000_0000..=0x1000_03FF`).
    internal_ram: Vec<u32>,
    /// External ARM work RAM (`0x1800_0000..`: 64 KiB on Type 2, 256 KiB on Type 3).
    arm_ram: Vec<u32>,
    /// Shared RAM banks (Type 1: 128 B in bank 0; Type 2: 64 KiB in bank 0; Type 3: 2 x 128 KiB).
    shareram: [Vec<u32>; 2],
    /// Type 3 bank selector written by ARM7 at `0x4000_0018` (`0` or `1`).
    ram_sel: u8,
    /// Type 2 external ROM decryption XOR table (`0x5000_0000..=0x5000_03FF`).
    xor_table: [u32; 256],
    /// Type 1 / Type 3 auxiliary 1 KiB RAM at `0x5000_0000..=0x5000_03FF`.
    aux_ram: Vec<u32>,
    /// Data written by 68000 for ARM7 to read.
    latch_68k_w: u32,
    /// Data written by ARM7 for 68000 to read.
    latch_arm_w: u32,
    /// Type 1 monotonic counter at `0x4000_000C`.
    type1_counter: u32,
    /// Pending FIQ level (Type 2 holds until ARM reads latch; Type 3 pulses).
    fiq_line: bool,
    /// One-shot FIQ pulse flag (Type 3).
    fiq_pulse: bool,
    /// Cached active fetch region for `fetch32` / `fetch16`.
    active_region: ActiveRegion,
}

impl ArmState {
    fn new(
        kind: PgmArmKind,
        mut internal_rom: Vec<u8>,
        external_rom_bytes: &[u8],
        region_hack: u8,
    ) -> Self {
        if internal_rom.len() < 0x4000 {
            internal_rom.resize(0x4000, 0x00);
        }

        let ext_words_len = match kind {
            PgmArmKind::Type1(_) => 0,
            PgmArmKind::Type2(_) => 0x0040_0000 / 4, // 4 MiB
            PgmArmKind::Type3(_) => 0x0080_0000 / 4, // 8 MiB
        };
        let mut external_rom = vec![0u32; ext_words_len];
        for (i, chunk) in
            external_rom_bytes.as_chunks::<4>().0.iter().take(ext_words_len).enumerate()
        {
            external_rom[i] = u32::from_le_bytes(*chunk);
        }

        let arm_ram_words = match kind {
            PgmArmKind::Type1(_) => 0,
            PgmArmKind::Type2(_) => 0x10000 / 4, // 64 KiB
            PgmArmKind::Type3(_) => 0x40000 / 4, // 256 KiB
        };
        let (share0_words, share1_words) = match kind {
            PgmArmKind::Type1(_) => (0x80 / 4, 0),
            PgmArmKind::Type2(_) => (0x10000 / 4, 0),
            PgmArmKind::Type3(_) => (0x20000 / 4, 0x20000 / 4),
        };

        let mut st = Self {
            kind,
            region_hack,
            internal_rom,
            external_rom,
            internal_ram: vec![0u32; 0x400 / 4],
            arm_ram: vec![0u32; arm_ram_words],
            shareram: [vec![0u32; share0_words], vec![0u32; share1_words]],
            ram_sel: 0,
            xor_table: [0u32; 256],
            aux_ram: vec![0u32; 0x400 / 4],
            latch_68k_w: 0,
            latch_arm_w: 0,
            type1_counter: 1,
            fiq_line: false,
            fiq_pulse: false,
            active_region: ActiveRegion::InternalRom,
        };
        st.init_game_defaults();
        st
    }

    fn init_game_defaults(&mut self) {
        if let PgmArmKind::Type3(Type3ArmSub::Dmnfrnt) = self.kind {
            // Demon Front expects ram_sel = 1 and region 0x0005 seeded in both shared banks.
            self.ram_sel = 1;
            let reg_val = if self.region_hack != 0xFF { u32::from(self.region_hack) } else { 5 };
            let idx = 0x158 / 4;
            if idx < self.shareram[0].len() {
                self.shareram[0][idx] = (self.shareram[0][idx] & 0xFFFF_0000) | reg_val;
            }
            if idx < self.shareram[1].len() {
                self.shareram[1][idx] = (self.shareram[1][idx] & 0xFFFF_0000) | reg_val;
            }
        }
    }

    fn reset(&mut self) {
        self.internal_ram.fill(0);
        self.arm_ram.fill(0);
        self.shareram[0].fill(0);
        self.shareram[1].fill(0);
        self.ram_sel = 0;
        self.xor_table = [0; 256];
        self.aux_ram.fill(0);
        self.latch_68k_w = 0;
        self.latch_arm_w = 0;
        self.type1_counter = 1;
        self.fiq_line = false;
        self.fiq_pulse = false;
        self.active_region = ActiveRegion::InternalRom;
        self.init_game_defaults();
    }

    #[inline]
    fn read_internal_rom_u32(&self, offset: u32) -> u32 {
        let a = (offset as usize) & 0x3FFC;
        u32::from_le_bytes([
            self.internal_rom[a],
            self.internal_rom[a + 1],
            self.internal_rom[a + 2],
            self.internal_rom[a + 3],
        ])
    }

    #[inline]
    fn read_external_rom_u32(&self, byte_offset: u32) -> u32 {
        if self.external_rom.is_empty() {
            return 0;
        }
        let word_idx = ((byte_offset >> 2) as usize) & (self.external_rom.len() - 1);
        let raw = self.external_rom[word_idx];
        match self.kind {
            PgmArmKind::Type2(_) => raw ^ self.xor_table[word_idx & 0xFF],
            _ => raw,
        }
    }

    #[inline]
    fn read_word_bus(&mut self, cpu: &mut Arm7Tdmi, addr: u32) -> u32 {
        let aligned = addr & !3;
        match self.kind {
            PgmArmKind::Type1(_) => match aligned {
                0x0000_0000..=0x0000_3FFC => self.read_internal_rom_u32(aligned),
                0x0810_0000..=0x083F_FFFC => 0,
                0x1000_0000..=0x1000_03FC => self.internal_ram[((aligned & 0x3FC) >> 2) as usize],
                0x4000_0000 => self.latch_68k_w,
                0x4000_000C => {
                    let v = self.type1_counter;
                    self.type1_counter = self.type1_counter.wrapping_add(1);
                    v
                }
                0x5000_0000..=0x5000_03FC => self.aux_ram[((aligned & 0x3FC) >> 2) as usize],
                0x5080_0000..=0x5080_003C => {
                    let idx = ((aligned & 0x3C) >> 2) as usize;
                    self.shareram[0][idx]
                }
                _ => 0,
            },
            PgmArmKind::Type2(_) => match aligned {
                0x0000_0000..=0x0000_3FFC => self.read_internal_rom_u32(aligned),
                0x0800_0000..=0x083F_FFFC => self.read_external_rom_u32(aligned - 0x0800_0000),
                0x1000_0000..=0x1000_03FC => self.internal_ram[((aligned & 0x3FC) >> 2) as usize],
                0x1800_0000..=0x1800_FFFC => self.arm_ram[((aligned & 0xFFFC) >> 2) as usize],
                0x3800_0000 => {
                    self.fiq_line = false;
                    self.latch_68k_w
                }
                0x4800_0000..=0x4800_FFFC => self.shareram[0][((aligned & 0xFFFC) >> 2) as usize],
                0x5000_0000..=0x5000_03FC => self.aux_ram[((aligned & 0x3FC) >> 2) as usize],
                _ => 0,
            },
            PgmArmKind::Type3(sub) => match aligned {
                0x0000_0000..=0x0000_3FFC => {
                    if (matches!(sub, Type3ArmSub::Svg)
                        && aligned == 0x0B90
                        && cpu.pc_address() == 0x0B90)
                        || (matches!(sub, Type3ArmSub::Svgpcb)
                            && aligned == 0x09E0
                            && cpu.pc_address() == 0x09E0)
                    {
                        cpu.cycles += 500;
                    }
                    self.read_internal_rom_u32(aligned)
                }
                0x0800_0000..=0x087F_FFFC => self.read_external_rom_u32(aligned - 0x0800_0000),
                0x1000_0000..=0x1000_03FC => {
                    if aligned == 0x1000_000C {
                        let pc = cpu.pc_address();
                        let eat = matches!(
                            (sub, pc),
                            (Type3ArmSub::Theglad | Type3ArmSub::Theglada, 0x07C4)
                                | (Type3ArmSub::Happy6, 0x0A08)
                                | (Type3ArmSub::Killbldp, 0x07D8)
                        );
                        if eat {
                            cpu.cycles += 500;
                        }
                    }
                    self.internal_ram[((aligned & 0x3FC) >> 2) as usize]
                }
                0x1800_0000..=0x1803_FFFC => {
                    if matches!(sub, Type3ArmSub::Dmnfrnt)
                        && aligned == 0x1800_0444
                        && cpu.pc_address() == 0x0800_0FEA
                    {
                        cpu.cycles += 500;
                    }
                    self.arm_ram[((aligned & 0x3_FFFC) >> 2) as usize]
                }
                0x3800_0000..=0x3800_FFFC => {
                    let bank = usize::from(self.ram_sel & 1);
                    self.shareram[bank][((aligned & 0xFFFC) >> 2) as usize]
                }
                0x4800_0000 => self.latch_68k_w,
                0x5000_0000..=0x5000_03FC => self.aux_ram[((aligned & 0x3FC) >> 2) as usize],
                _ => 0,
            },
        }
    }

    #[inline]
    fn write_word_bus(&mut self, cpu: &mut Arm7Tdmi, addr: u32, value: u32, mask: u32) {
        let aligned = addr & !3;
        match self.kind {
            PgmArmKind::Type1(_) => match aligned {
                0x1000_0000..=0x1000_03FC => {
                    let slot = &mut self.internal_ram[((aligned & 0x3FC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x4000_0000 => {
                    self.latch_arm_w = (self.latch_arm_w & !mask) | (value & mask);
                    self.latch_68k_w &= !mask;
                }
                0x4000_0008 => {}
                0x5000_0000..=0x5000_03FC => {
                    let slot = &mut self.aux_ram[((aligned & 0x3FC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x5080_0000..=0x5080_003C => {
                    let slot = &mut self.shareram[0][((aligned & 0x3C) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                _ => {}
            },
            PgmArmKind::Type2(sub) => match aligned {
                0x1000_0000..=0x1000_03FC => {
                    let slot = &mut self.internal_ram[((aligned & 0x3FC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x1800_0000..=0x1800_FFFC => {
                    let slot = &mut self.arm_ram[((aligned & 0xFFFC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x3800_0000 => {
                    self.latch_arm_w = (self.latch_arm_w & !mask) | (value & mask);
                }
                0x4800_0000..=0x4800_FFFC => {
                    let mut val = value;
                    if aligned == 0x4800_0138 && self.region_hack != 0xFF {
                        let pc = cpu.pc_address();
                        let hit = matches!(
                            (sub, pc),
                            (Type2ArmSub::Kov2, 0x0190)
                                | (Type2ArmSub::Kov2p, 0x01B0)
                                | (Type2ArmSub::Martmast, 0x0170)
                        );
                        if hit {
                            val = (val & 0xFFFF_0000) | u32::from(self.region_hack);
                        }
                    }
                    let slot = &mut self.shareram[0][((aligned & 0xFFFC) >> 2) as usize];
                    *slot = (*slot & !mask) | (val & mask);
                }
                0x5000_0000..=0x5000_03FC => {
                    let idx = ((aligned & 0x3FC) >> 2) as usize;
                    let slot = &mut self.aux_ram[idx];
                    *slot = (*slot & !mask) | (value & mask);
                    if (mask & 0x0000_00FF) != 0 {
                        let b = value & 0xFF;
                        self.xor_table[idx] = (b << 24) | (b << 8);
                    }
                }
                _ => {}
            },
            PgmArmKind::Type3(_) => match aligned {
                0x1000_0000..=0x1000_03FC => {
                    let slot = &mut self.internal_ram[((aligned & 0x3FC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x1800_0000..=0x1803_FFFC => {
                    let slot = &mut self.arm_ram[((aligned & 0x3_FFFC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x3800_0000..=0x3800_FFFC => {
                    let bank = usize::from(self.ram_sel & 1);
                    let slot = &mut self.shareram[bank][((aligned & 0xFFFC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                0x4000_0018 => {
                    self.ram_sel = (value & 1) as u8;
                }
                0x4800_0000 => {
                    self.latch_arm_w = (self.latch_arm_w & !mask) | (value & mask);
                }
                0x5000_0000..=0x5000_03FC => {
                    let slot = &mut self.aux_ram[((aligned & 0x3FC) >> 2) as usize];
                    *slot = (*slot & !mask) | (value & mask);
                }
                _ => {}
            },
        }
    }

    #[inline]
    fn check_fiq(&mut self, cpu: &mut Arm7Tdmi) {
        if (self.fiq_line || self.fiq_pulse) && !cpu.cpsr.fiq_disable() {
            self.fiq_pulse = false;
            arm7_raise_fiq(cpu, self);
        }
    }
}

/// Raises an ARM7TDMI FIQ exception (`PC = 0x1C`, `CPSR.M = FIQ`, `I=1`, `F=1`).
fn arm7_raise_fiq<B: ArmBus + ?Sized>(cpu: &mut Arm7Tdmi, bus: &mut B) {
    if cpu.cpsr.fiq_disable() {
        return;
    }
    let cpsr = cpu.cpsr;
    let instr_width = cpu.instruction_length();
    cpu.set_privilege_mode(PrivilegeMode::Fiq);
    cpu.cpsr.set_priv_mode(PrivilegeMode::Fiq);
    cpu.gprs[ARM_LR] = cpu.gprs[ARM_PC].wrapping_sub(instr_width).wrapping_add(WORD_SIZE_ARM);
    cpu.gprs[ARM_PC] = BASE_FIQ;
    cpu.set_mode(ExecutionMode::Arm);
    cpu.cycles += cpu.write_pc_arm(bus);
    cpu.spsr = cpsr;
    cpu.cpsr.set_irq_disable(true);
    cpu.cpsr.0 |= 0x40; // Set CPSR.F (FIQ disable)
    cpu.halted = false;
}

impl ArmBus for ArmState {
    fn load32(&mut self, cpu: &mut Arm7Tdmi, address: u32, cycles: &mut i32) -> u32 {
        *cycles += 1;
        let word = self.read_word_bus(cpu, address);
        let rot = (address & 3) * 8;
        word.rotate_right(rot)
    }

    fn load16(&mut self, cpu: &mut Arm7Tdmi, address: u32, cycles: &mut i32) -> u32 {
        *cycles += 1;
        let word = self.read_word_bus(cpu, address);
        let shift = (address & 2) * 8;
        let half = (word >> shift) & 0xFFFF;
        if (address & 1) != 0 { half.rotate_right(8) } else { half }
    }

    fn load8(&mut self, cpu: &mut Arm7Tdmi, address: u32, cycles: &mut i32) -> u32 {
        *cycles += 1;
        let word = self.read_word_bus(cpu, address);
        let shift = (address & 3) * 8;
        (word >> shift) & 0xFF
    }

    fn store32(&mut self, cpu: &mut Arm7Tdmi, address: u32, value: u32, cycles: &mut i32) {
        *cycles += 1;
        self.write_word_bus(cpu, address, value, 0xFFFF_FFFF);
    }

    fn store16(&mut self, cpu: &mut Arm7Tdmi, address: u32, value: u16, cycles: &mut i32) {
        *cycles += 1;
        let shift = (address & 2) * 8;
        let mask = 0xFFFFu32 << shift;
        self.write_word_bus(cpu, address, u32::from(value) << shift, mask);
    }

    fn store8(&mut self, cpu: &mut Arm7Tdmi, address: u32, value: u8, cycles: &mut i32) {
        *cycles += 1;
        let shift = (address & 3) * 8;
        let mask = 0xFFu32 << shift;
        self.write_word_bus(cpu, address, u32::from(value) << shift, mask);
    }

    fn fetch32(&self, masked_offset: u32) -> u32 {
        match self.active_region {
            ActiveRegion::InternalRom => self.read_internal_rom_u32(masked_offset),
            ActiveRegion::ExternalRom => self.read_external_rom_u32(masked_offset),
            ActiveRegion::InternalRam => {
                self.internal_ram[((masked_offset >> 2) as usize) & (self.internal_ram.len() - 1)]
            }
            ActiveRegion::ArmRam => {
                if self.arm_ram.is_empty() {
                    0
                } else {
                    self.arm_ram[((masked_offset >> 2) as usize) & (self.arm_ram.len() - 1)]
                }
            }
            ActiveRegion::ShareRam => {
                let bank = match self.kind {
                    PgmArmKind::Type3(_) => usize::from(self.ram_sel & 1),
                    _ => 0,
                };
                let slice = &self.shareram[bank];
                if slice.is_empty() {
                    0
                } else {
                    slice[((masked_offset >> 2) as usize) & (slice.len() - 1)]
                }
            }
            ActiveRegion::Null => 0,
        }
    }

    fn fetch16(&self, masked_offset: u32) -> u16 {
        let word = self.fetch32(masked_offset & !3);
        let shift = (masked_offset & 2) * 8;
        ((word >> shift) & 0xFFFF) as u16
    }

    fn set_active_region(&mut self, cpu: &mut Arm7Tdmi, address: u32) {
        let thumb_bit = if cpu.execution_mode == ExecutionMode::Thumb { 2 } else { 0 };
        let (region, mask) = match address {
            0x0000_0000..=0x0000_3FFF => (ActiveRegion::InternalRom, 0x0000_3FFC),
            0x0800_0000..=0x087F_FFFF if !self.external_rom.is_empty() => {
                let byte_mask = ((self.external_rom.len() * 4) - 1) as u32 & !3;
                (ActiveRegion::ExternalRom, byte_mask)
            }
            0x1000_0000..=0x1000_03FF => (ActiveRegion::InternalRam, 0x0000_03FC),
            0x1800_0000..=0x1803_FFFF if !self.arm_ram.is_empty() => {
                let byte_mask = ((self.arm_ram.len() * 4) - 1) as u32 & !3;
                (ActiveRegion::ArmRam, byte_mask)
            }
            0x3800_0000..=0x3800_FFFF if matches!(self.kind, PgmArmKind::Type3(_)) => {
                (ActiveRegion::ShareRam, 0x0000_FFFC)
            }
            0x4800_0000..=0x4800_FFFF if matches!(self.kind, PgmArmKind::Type2(_)) => {
                (ActiveRegion::ShareRam, 0x0000_FFFC)
            }
            _ => (ActiveRegion::Null, 0),
        };
        self.active_region = region;
        cpu.active_mask = mask | thumb_bit;
        cpu.active_seq_cycles32 = 0;
        cpu.active_seq_cycles16 = 0;
        cpu.active_nonseq_cycles32 = 0;
        cpu.active_nonseq_cycles16 = 0;
    }

    fn process_events(&mut self, _cpu: &mut Arm7Tdmi) {}

    fn read_cpsr(&mut self, cpu: &mut Arm7Tdmi) {
        self.check_fiq(cpu);
    }

    fn on_reset(&mut self, cpu: &mut Arm7Tdmi) {
        // ARM7 hardware reset enters Supervisor mode with IRQ and FIQ masked (0xD3).
        cpu.set_privilege_mode(PrivilegeMode::Supervisor);
        cpu.cpsr = Psr(0xD3);
    }
}

/// Complete IGS027A ARM7TDMI coprocessor module attached to a PGM board.
#[derive(Clone, Debug)]
pub struct PgmArm {
    cpu: Arm7Tdmi,
    bus: ArmState,
    clock_hz: u32,
}

impl PgmArm {
    /// Creates and resets a new IGS027A ARM7 coprocessor.
    #[must_use]
    pub fn new(
        kind: PgmArmKind,
        clock_hz: u32,
        internal_rom: Vec<u8>,
        external_rom_bytes: &[u8],
        region_hack: u8,
    ) -> Self {
        let mut bus = ArmState::new(kind, internal_rom, external_rom_bytes, region_hack);
        let mut cpu = Arm7Tdmi::new();
        cpu.reset(&mut bus);
        Self { cpu, bus, clock_hz }
    }

    /// Returns the configured ARM7 clock frequency in Hz.
    #[inline]
    #[must_use]
    pub const fn clock_hz(&self) -> u32 {
        self.clock_hz
    }

    /// Resets the ARM7 CPU and its RAM, latches, and XOR table.
    pub fn reset(&mut self) {
        self.bus.reset();
        self.cpu.reset(&mut self.bus);
    }

    /// Runs the ARM7 coprocessor for approximately `cycles` clock cycles.
    ///
    /// Loops [`Arm7Tdmi::run_loop`] until the cycle budget is consumed because
    /// `BX` ARM <-> Thumb switches set `next_event = cycles` to break out of the
    /// inner mode-specialized loop cleanly.
    pub fn run_cycles(&mut self, cycles: i32) {
        if cycles <= 0 {
            return;
        }
        self.cpu.cycles = 0;
        while self.cpu.cycles < cycles {
            if self.bus.fiq_line || self.bus.fiq_pulse {
                self.bus.check_fiq(&mut self.cpu);
            }
            self.cpu.next_event = cycles;
            let before = self.cpu.cycles;
            self.cpu.run_loop(&mut self.bus);
            if self.cpu.cycles == before {
                self.cpu.cycles += 1;
            }
        }
        self.cpu.cycles = 0;
        self.cpu.next_event = 0;
    }

    /// Reads a 16-bit big-endian word from ARM7 space on the 68000 bus.
    ///
    /// Returns `Some(word)` if `addr` is handled by this ARM7 protection configuration.
    pub fn m68k_read_word(&mut self, addr: u32) -> Option<u16> {
        let a = addr & 0x00FF_FFFE;
        match self.bus.kind {
            PgmArmKind::Type1(_) => match a {
                0x4F_0000..=0x4F_003E => {
                    let word_off = ((a - 0x4F_0000) >> 1) as usize;
                    if a == 0x4F_0008 && self.bus.region_hack != 0xFF {
                        return Some(u16::from(self.bus.region_hack));
                    }
                    // MAME share16[BYTE_XOR_LE(offset << 1)]: low 16 bits of shareram[word_off].
                    let w = self.bus.shareram[0].get(word_off).copied().unwrap_or(0);
                    Some((w & 0xFFFF) as u16)
                }
                0x50_0000 => Some((self.bus.latch_arm_w & 0xFFFF) as u16),
                0x50_0002 => Some((self.bus.latch_arm_w >> 16) as u16),
                _ => None,
            },
            PgmArmKind::Type2(_) => match a {
                0xD0_0000..=0xD0_FFFE => {
                    let word_off = ((a - 0xD0_0000) >> 1) as usize;
                    let w = self.bus.shareram[0][word_off >> 1];
                    // MAME share16[BYTE_XOR_LE(word_off)]: even = low 16 bits, odd = high 16 bits.
                    Some(if (word_off & 1) == 0 { (w & 0xFFFF) as u16 } else { (w >> 16) as u16 })
                }
                0xD1_0000 => Some((self.bus.latch_arm_w & 0xFFFF) as u16),
                _ => None,
            },
            PgmArmKind::Type3(_) => match a {
                0x50_0000..=0x50_FFFE => {
                    let bank = usize::from((self.bus.ram_sel & 1) ^ 1);
                    let word_off = ((a - 0x50_0000) >> 1) as usize;
                    let w = self.bus.shareram[bank][word_off >> 1];
                    // MAME share16[BYTE_XOR_LE(word_off)]: even = low 16 bits, odd = high 16 bits.
                    Some(if (word_off & 1) == 0 { (w & 0xFFFF) as u16 } else { (w >> 16) as u16 })
                }
                0x5C_0000 => Some(0),
                0x5C_0300 => Some((self.bus.latch_arm_w & 0xFFFF) as u16),
                _ => None,
            },
        }
    }

    /// Writes a 16-bit big-endian word to ARM7 space from the 68000 bus.
    ///
    /// Returns `true` if `addr` was claimed by this ARM7 protection configuration.
    pub fn m68k_write_word(&mut self, addr: u32, data: u16, mask: u16) -> bool {
        let a = addr & 0x00FF_FFFE;
        match self.bus.kind {
            PgmArmKind::Type1(sub) => match a {
                0x4F_0000..=0x4F_003E => {
                    let word_off = ((a - 0x4F_0000) >> 1) as usize;
                    if let Some(slot) = self.bus.shareram[0].get_mut(word_off) {
                        let m32 = u32::from(mask);
                        *slot = (*slot & !m32) | (u32::from(data) & m32);
                    }
                    true
                }
                0x50_0000..=0x50_0004 => {
                    let offset = (a - 0x50_0000) >> 1;
                    let remap_kovshp = matches!(
                        sub,
                        Type1ArmSub::Kovshp
                            | Type1ArmSub::Kovshxas
                            | Type1ArmSub::Kovlsqh2
                            | Type1ArmSub::Kovqhsgs
                    );
                    if remap_kovshp {
                        match offset {
                            0 => {
                                self.bus.latch_68k_w =
                                    (self.bus.latch_68k_w & 0xFFFF_0000) | u32::from(data);
                            }
                            1 => {
                                let remapped = remap_kovshp_command(data);
                                self.bus.latch_68k_w = (self.bus.latch_68k_w & 0x0000_FFFF)
                                    | (u32::from(remapped) << 16);
                            }
                            _ => {}
                        }
                        return true;
                    }
                    match offset {
                        0 => {
                            self.bus.latch_68k_w =
                                (self.bus.latch_68k_w & 0xFFFF_0000) | u32::from(data);
                            true
                        }
                        1 => {
                            self.bus.latch_68k_w =
                                (self.bus.latch_68k_w & 0x0000_FFFF) | (u32::from(data) << 16);
                            true
                        }
                        _ => false,
                    }
                }
                _ => false,
            },
            PgmArmKind::Type2(_) => match a {
                0xD0_0000..=0xD0_FFFE => {
                    let word_off = ((a - 0xD0_0000) >> 1) as usize;
                    let slot = &mut self.bus.shareram[0][word_off >> 1];
                    if (word_off & 1) == 0 {
                        let m32 = u32::from(mask);
                        *slot = (*slot & !m32) | (u32::from(data) & m32);
                    } else {
                        let m32 = u32::from(mask) << 16;
                        *slot = (*slot & !m32) | ((u32::from(data) << 16) & m32);
                    }
                    true
                }
                0xD1_0000 => {
                    let m32 = u32::from(mask);
                    self.bus.latch_68k_w = (self.bus.latch_68k_w & !m32) | (u32::from(data) & m32);
                    self.bus.fiq_line = true;
                    self.bus.check_fiq(&mut self.cpu);
                    true
                }
                _ => false,
            },
            PgmArmKind::Type3(_) => match a {
                0x50_0000..=0x50_FFFE => {
                    let bank = usize::from((self.bus.ram_sel & 1) ^ 1);
                    let word_off = ((a - 0x50_0000) >> 1) as usize;
                    let slot = &mut self.bus.shareram[bank][word_off >> 1];
                    if (word_off & 1) == 0 {
                        let m32 = u32::from(mask);
                        *slot = (*slot & !m32) | (u32::from(data) & m32);
                    } else {
                        let m32 = u32::from(mask) << 16;
                        *slot = (*slot & !m32) | ((u32::from(data) << 16) & m32);
                    }
                    true
                }
                0x5C_0000 => {
                    self.bus.fiq_pulse = true;
                    self.bus.check_fiq(&mut self.cpu);
                    true
                }
                0x5C_0300 => {
                    let m32 = u32::from(mask);
                    self.bus.latch_68k_w = (self.bus.latch_68k_w & !m32) | (u32::from(data) & m32);
                    true
                }
                _ => false,
            },
        }
    }
}

impl Stateful for PgmArm {
    /// Section `PGMA`, version 1.
    fn state(&mut self, io: &mut StateIo) {
        io.section(*b"PGMA", 1, |io, _| {
            self.cpu.state(io);
            for w in &mut self.bus.internal_ram {
                w.state(io);
            }
            for w in &mut self.bus.arm_ram {
                w.state(io);
            }
            for w in &mut self.bus.shareram[0] {
                w.state(io);
            }
            for w in &mut self.bus.shareram[1] {
                w.state(io);
            }
            self.bus.ram_sel.state(io);
            for w in &mut self.bus.xor_table {
                w.state(io);
            }
            for w in &mut self.bus.aux_ram {
                w.state(io);
            }
            self.bus.latch_68k_w.state(io);
            self.bus.latch_arm_w.state(io);
            self.bus.type1_counter.state(io);
            self.bus.fiq_line.state(io);
            self.bus.fiq_pulse.state(io);
            if io.loading() {
                let pc = self.cpu.pc_address();
                self.bus.set_active_region(&mut self.cpu, pc);
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn type2_shared_ram_byte_xor_and_latch_fiq() {
        let mut arm = PgmArm::new(
            PgmArmKind::Type2(Type2ArmSub::Kov2),
            20_000_000,
            vec![0; 0x4000],
            &[],
            0xFF,
        );
        // 68000 writes 0x1234 at 0xD00000 (low halfword) and 0x5678 at 0xD00002 (high halfword)
        // -> little-endian ARM7 sees 0x5678_1234.
        assert!(arm.m68k_write_word(0xD0_0000, 0x1234, 0xFFFF));
        assert!(arm.m68k_write_word(0xD0_0002, 0x5678, 0xFFFF));
        assert_eq!(arm.bus.shareram[0][0], 0x5678_1234);
        assert_eq!(arm.m68k_read_word(0xD0_0000), Some(0x1234));
        assert_eq!(arm.m68k_read_word(0xD0_0002), Some(0x5678));

        // 68000 latch write asserts FIQ line and sets latch_68k_w.
        assert!(arm.m68k_write_word(0xD1_0000, 0xABCD, 0xFFFF));
        assert_eq!(arm.bus.latch_68k_w, 0xABCD);
        assert!(arm.bus.fiq_line);

        // Savestate roundtrip.
        let mut save_io = StateIo::save();
        arm.state(&mut save_io);
        let bytes = save_io.into_bytes();

        let mut loaded = PgmArm::new(
            PgmArmKind::Type2(Type2ArmSub::Kov2),
            20_000_000,
            vec![0; 0x4000],
            &[],
            0xFF,
        );
        let mut load_io = StateIo::load(bytes);
        loaded.state(&mut load_io);
        assert!(load_io.failed().is_none());
        assert_eq!(loaded.m68k_read_word(0xD0_0000), Some(0x1234));
        assert_eq!(loaded.bus.latch_68k_w, 0xABCD);
        assert!(loaded.bus.fiq_line);
    }
}
