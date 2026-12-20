//! Tempest's board: the colour generator with a tube on its side, the mathbox, two POKEYs whose
//! pot inputs read the spinner and the switches, and an EAROM.
//!
//! Ported from MAME's `src/mame/atari/tempest.cpp` (`BSD-3-Clause`, Brad Oliver, Bernd Wiebelt and
//! Allard van der Bas).

use cab_board::{ArcadePad, ControlHint, DriverConfig, FrameInput};
use forge_pokey::Load;

use super::avg_board::Hw;
use super::pad::{Dial, DialFeel, bit, held};

/// Each POKEY's output, half of the sound.
pub const LOAD: Load = Load::PullUp { ohms: 10_000, picofarads: 15_000, full: 16_384 };

/// The spinner has 72 steps a turn, and the game moves the claw a lane for a few of them: a full push
/// crosses the web in well under a second, and a light one moves it lane by lane.
const FEEL: DialFeel = DialFeel { full: 1400, least: 60, tap: 420, mouse: 330 };

/// The spinner's port with the cabinet switch and the pull-ups.
const DIAL: usize = 0;
/// The buttons, the starts and the two switches on the mathbox board.
const BUTTONS: usize = 1;
const COINS: usize = 2;
const DSW1: usize = 3;
const DSW2: usize = 4;

/// A read of the board's input and chip addresses.
pub fn read(hw: &mut Hw, a: u16) -> u8 {
    match a {
        0x0C00 => hw.ports[COINS] | hw.halt_and_clock(),
        0x0D00 => hw.ports[DSW1],
        0x0E00 => hw.ports[DSW2],
        0x6050 => hw.earom.read(),
        0x6060 => hw.math.low(),
        0x6070 => hw.math.high(),
        0x60C0..=0x60CF => hw.read_pokey(0, a),
        0x60D0..=0x60DF => hw.read_pokey(1, a),
        _ => 0,
    }
}

/// A write to them.
pub fn write(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x0800..=0x080F => {
            hw.draw();
            hw.avg.colours[usize::from(a & 15)] = v;
        }
        0x4000 => {
            hw.draw();
            hw.avg.set_flip(v & 8 != 0, v & 0x10 != 0);
        }
        0x4800 => hw.go(),
        0x5000 => {
            hw.irq = false;
            hw.kicked = hw.cycle;
        }
        0x5800 => hw.halt(),
        0x6000..=0x603F => hw.earom.write(a, v),
        0x6040 => hw.earom.control(v),
        0x6080..=0x609F => hw.math.go(a, v),
        0x60C0..=0x60CF => hw.pokey(0).write(a, v),
        0x60D0..=0x60DF => hw.pokey(1).write(a, v),
        0x60E0 => hw.select = v & 4,
        _ => {}
    }
}

/// Sets the pot inputs from the switches and the spinner: a switch that is open charges its pot
/// line at once, a closed one never.
pub fn turn(hw: &mut Hw) {
    let dial = hw.ports[DIAL] & 0xF0 | (hw.dial & 0x0F) as u8;
    let buttons = hw.ports[BUTTONS];
    for (n, v) in [(0, dial), (1, buttons)] {
        let p = hw.pokey(n);
        for i in 0..8 {
            p.set_pot(i, if v >> i & 1 != 0 { 0 } else { 228 });
        }
    }
}

/// Sets the switches for a frame; returns the steps the spinner turns in it.
pub fn set_inputs(
    hw: &mut Hw,
    dials: &mut [Dial; 2],
    input: &FrameInput,
    config: &DriverConfig,
) -> i32 {
    // Two players take turns on one spinner: either pad turns it.
    let turned: i32 = dials.iter_mut().enumerate().map(|(p, d)| d.turn(input, p, FEEL)).sum();
    let any = |b: u16| held(input, 0, b) || held(input, 1, b);
    let pulled = |t: usize| input.triggers[..2].iter().any(|x| x[t] > 40);
    let fire = any(ArcadePad::BTN1) || any(ArcadePad::BTN6) || pulled(1) || input.pointer.left;
    let zap = any(ArcadePad::BTN2)
        || any(ArcadePad::BTN3)
        || any(ArcadePad::BTN5)
        || pulled(0)
        || input.pointer.right;
    let pads = &input.pads;
    hw.ports[DIAL] = 0xF0;
    hw.ports[BUTTONS] = 0x87
        | bit(0x08, !zap)
        | bit(0x10, !fire)
        | bit(0x20, !pads[0].has(ArcadePad::START))
        | bit(0x40, !pads[1].has(ArcadePad::START));
    hw.ports[COINS] = 0x29
        | bit(0x02, !pads[1].has(ArcadePad::COIN))
        | bit(0x04, !pads[0].has(ArcadePad::COIN))
        | bit(0x10, !input.service_active);
    hw.ports[DSW1] = if input.dip_a != 0 { input.dip_a } else { bit(0x02, config.free_play) };
    hw.ports[DSW2] = input.dip_b;
    turn(hw);
    turned
}

/// The controls.
pub fn hints() -> Vec<ControlHint> {
    vec![
        ("Left stick, D-pad, mouse", "spin, right is clockwise"),
        ("A or R2", "fire"),
        ("B or L2", "Superzapper"),
    ]
}
