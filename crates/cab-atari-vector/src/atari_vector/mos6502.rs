//! The boards' 6502s (`cab_board::mos6502`).

pub use cab_board::mos6502::*;

/// Cycles of a 1.512 MHz processor that the 12.096 MHz boards' watchdogs wait: 256 of the 3 kHz clock.
pub const WATCHDOG: u64 = 4096 / 8 * 256;
