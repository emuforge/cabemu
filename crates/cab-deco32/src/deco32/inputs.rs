//! The boards' input words, all active low.

use cab_board::{ArcadePad, FrameInput};

/// A JAMMA half word: stick, buttons 1 to 3 and, when `start` is set, the start button.
#[must_use]
pub fn stick(pad: ArcadePad, buttons: usize, start: bool) -> u16 {
    const BITS: [u16; 7] = [
        ArcadePad::UP,
        ArcadePad::DOWN,
        ArcadePad::LEFT,
        ArcadePad::RIGHT,
        ArcadePad::BTN1,
        ArcadePad::BTN2,
        ArcadePad::BTN3,
    ];
    let mut v = 0xFF;
    for (i, &b) in BITS.iter().enumerate().take(4 + buttons) {
        if pad.has(b) {
            v &= !(1 << i);
        }
    }
    if start && pad.has(ArcadePad::START) { v & !0x80 } else { v }
}

/// Two players' half words, player `first` in the low one.
#[must_use]
pub fn sticks(input: &FrameInput, first: usize, buttons: usize, start: bool) -> u16 {
    stick(input.pads[first], buttons, start) | stick(input.pads[first + 1], buttons, start) << 8
}

/// Whether the service coin switch is held.
#[must_use]
pub fn service(input: &FrameInput) -> bool {
    input.pads.iter().any(|p| p.has(ArcadePad::SERVICE))
}

/// Whether the test switch is held.
#[must_use]
pub fn test(input: &FrameInput) -> bool {
    input.service_active || input.pads.iter().any(|p| p.has(ArcadePad::TEST))
}

/// `word` with bit `bit` low while `held`.
#[must_use]
pub const fn low(word: u16, bit: u32, held: bool) -> u16 {
    if held { word & !(1 << bit) } else { word }
}

/// The first `n` players' coin switches from bit 0.
#[must_use]
pub fn coins(input: &FrameInput, n: usize) -> u16 {
    (0..n).fold(0xFFFF, |w, p| low(w, p as u32, input.pads[p].has(ArcadePad::COIN)))
}

/// The buttons of a six-button game's second row.
pub const KICKS: [u16; 3] = [ArcadePad::BTN4, ArcadePad::BTN5, ArcadePad::BTN6];
