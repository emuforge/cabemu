//! Orca's Z80 boards of 1982 to 1984.

pub mod espial;
pub mod funkybee;
pub mod marineb;
mod roms;
mod sound;
pub mod vastar;
pub mod zodiack;

pub use roms::ROM_SETS;

/// The ports of every game here.
const PORTS: &str = include_str!("ports.tsv");
/// The ports' names, and the place of each in what a board gets.
const TAGS: [&str; 10] = ["P1", "P2", "SYSTEM", "DSW", "DSW0", "DSW1", "DSW2", "IN0", "IN1", "IN2"];
const P1: usize = 0;
const P2: usize = 1;
const SYSTEM: usize = 2;
const DSW: usize = 3;
const DSW0: usize = 4;
const DSW1: usize = 5;
const DSW2: usize = 6;
const IN0: usize = 7;
const IN1: usize = 8;
const IN2: usize = 9;

/// The colours of two PROMs with four bits each.
fn colours(proms: &[u8]) -> Vec<crate::kit::Rgba> {
    use crate::kit::gfx::{BLUE, rgb332};
    let (low, high) = proms.split_at(0x100);
    low.iter().zip(high).map(|(l, h)| rgb332(l & 15 | h << 4, BLUE[0])).collect()
}
