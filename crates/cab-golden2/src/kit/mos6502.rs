//! The boards' 6502s (`cab_board::mos6502`).

pub use cab_board::mos6502::*;

/// Where a side starts to count: the processor leaves reset after eight of the board's cycles, of
/// which [`forge_6502::Cpu::step`] counts seven.
pub const START: u64 = 1;
