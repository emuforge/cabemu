//! The Z80 as the boards create it.

/// A Z80 at power on, with MAME's values for the registers a real chip leaves undefined
/// (Young, 2.5): A `00`, F `40`, BC, DE, HL, the alternate set and SP `0000`, IX and IY `FFFF`.
#[must_use]
pub fn power_on() -> forge_z80::Cpu {
    let mut cpu = forge_z80::Cpu::new();
    cpu.a = 0x00;
    cpu.f = 0x40;
    cpu.bc = 0;
    cpu.de = 0;
    cpu.hl = 0;
    cpu.af_alt = 0;
    cpu.bc_alt = 0;
    cpu.de_alt = 0;
    cpu.hl_alt = 0;
    cpu.sp = 0;
    cpu.ix = 0xFFFF;
    cpu.iy = 0xFFFF;
    cpu
}
