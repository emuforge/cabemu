//! What the boards of this crate share: the machine around a board, its frame clock and
//! inputs, tiles and the indexed picture, and the chips' sound at their own rates.

pub mod colors;
pub mod crtc;
pub mod dial;
pub mod gfx;
pub mod inputs;
pub mod m6502;
pub mod machine;
pub mod opn;
pub mod roms;
pub mod sn76477;
pub mod sound;
