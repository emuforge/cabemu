//! The boards of Black Widow, Gravitar and Space Duel: the colour generator, two POKEYs through
//! op-amps, and an EAROM.
//!
//! Ported from MAME's `src/mame/atari/bwidow.cpp` (`BSD-3-Clause`, Brad Oliver, Bernd Wiebelt and
//! Allard van der Bas) and `bwidow_a.cpp` (`BSD-3-Clause`, Couriersud).

use cab_board::{ArcadePad, ControlHint, DriverConfig, FrameInput};
use forge_pokey::Load;
use forge_state::{StateIo, Stateful};

use super::avg_board::{Game, Hw, POKEY_RATE};
use super::discrete::Rc;
use super::pad::{bit, held, left, right, ways};

/// The POKEYs' op-amps on Black Widow, 1/3,000 volt a step.
pub const CRISP: Load = Load::OpAmp { ohms: 1000, picofarads: 15_000, full: 15_000 };
/// The same on Gravitar and Space Duel, whose capacitors are larger.
pub const SMOOTH: Load = Load::OpAmp { ohms: 1000, picofarads: 220_000, full: 15_000 };

/// What the POKEYs go through: the second one is amplified ten times, past the op-amp's 15 volts,
/// for the rumble of thrust and explosions, and both are mixed.
#[derive(Clone, Debug)]
pub struct Amps {
    /// The capacitors of the second POKEY's amplifier: its input's, and beside its feedback.
    input: Rc,
    feedback: Rc,
    /// The first POKEY's capacitor into the mixer.
    first: Rc,
    /// The mixer's gain for the amplifier.
    share: f64,
    out: Vec<i16>,
}

impl Amps {
    /// Black Widow's parts, or with `widow` unset Gravitar's and Space Duel's.
    pub fn new(widow: bool) -> Self {
        let step = 1.0 / POKEY_RATE;
        let (feedback, mix) = if widow { (100e-12, 22e3) } else { (1e-9, 10e3) };
        Self {
            input: Rc::at(100e3, 0.22e-6, step),
            feedback: Rc::at(1e6, feedback, step),
            first: Rc::at(3.9e3, 0.22e-6, step),
            share: 3.9e3 / mix,
            out: Vec::new(),
        }
    }

    /// Both POKEYs' sound, mixed.
    pub fn mix(&mut self, first: &[i16], second: &[i16]) -> &[i16] {
        self.out.clear();
        for (&a, &b) in first.iter().zip(second) {
            let (a, b) = (f64::from(a) / 3000.0, f64::from(b) / 3000.0);
            let loud = (-10.0 * self.feedback.low(self.input.high(b))).clamp(-15.0, 13.5);
            // The second op-amp turns it over again, and the mixer turns both over.
            let turned = (-loud).min(13.5);
            let v = -(self.first.high(a) + turned * self.share);
            self.out.push((v * 4096.0).clamp(-32_768.0, 32_767.0) as i16);
        }
        &self.out
    }
}

impl Stateful for Amps {
    fn state(&mut self, io: &mut StateIo) {
        self.input.state(io);
        self.feedback.state(io);
        self.first.state(io);
    }
}

const COINS: usize = 0;
const STICK: usize = 1;
const SECOND: usize = 2;
const DSW0: usize = 3;
const DSW1: usize = 4;
const DSW2: usize = 5;

/// A read of Black Widow's and Gravitar's input and chip addresses.
pub fn read(hw: &mut Hw, a: u16) -> u8 {
    match a {
        0x6000..=0x67FF => read_pokey(hw, 0, a),
        0x6800..=0x6FFF => read_pokey(hw, 1, a),
        0x7000 => hw.earom.read(),
        0x7800 => hw.ports[COINS] | hw.halt_and_clock(),
        0x8000 => hw.ports[STICK],
        0x8800 => hw.ports[SECOND],
        _ => 0,
    }
}

/// The POKEYs' pot inputs are wired to the DIP switches.
fn read_pokey(hw: &mut Hw, n: usize, a: u16) -> u8 {
    if a & 0x3F0 != 0 {
        // The chip again at other addresses, which the programs only clear.
        return hw.pokey(n).read(a);
    }
    hw.read_switched(n, a, hw.ports[DSW0 + n])
}

/// A write to them.
pub fn write(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x6000..=0x67FF => hw.pokey(0).write(a, v),
        0x6800..=0x6FFF => hw.pokey(1).write(a, v),
        0x8840 => hw.go(),
        0x8880 => hw.halt(),
        0x88C0 => hw.irq = false,
        0x8900 => hw.earom.control(v),
        0x8940..=0x897F => hw.earom.write(a, v),
        _ => {}
    }
}

/// A read of Space Duel's input and chip addresses.
pub fn read_duel(hw: &mut Hw, a: u16) -> u8 {
    match a {
        0x0800 => hw.ports[COINS] | hw.halt_and_clock(),
        0x0900..=0x0907 => {
            // Two switches an address on bits 7 and 6: the players' by turns, then options.
            let (one, two, options) = (hw.ports[STICK], hw.ports[SECOND], hw.ports[DSW2]);
            let pair =
                |v: u8, high: u8, low: u8| bit(0x80, v & high != 0) | bit(0x40, v & low != 0);
            match a & 7 {
                0 => pair(one, 0x08, 0x04),
                1 => pair(two, 0x08, 0x04),
                2 => pair(one, 0x01, 0x02),
                3 => pair(two, 0x01, 0x02),
                4 => pair(one, 0x10, 0x20),
                5 => bit(0x80, two & 0x10 != 0) | bit(0x40, options & 1 == 0),
                6 => bit(0x80, one & 0x40 != 0) | bit(0x40, options & 2 == 0),
                _ => bit(0x40, options & 4 == 0),
            }
        }
        0x0A00 => hw.earom.read(),
        0x1000..=0x13FF => read_pokey(hw, 0, a),
        0x1400..=0x17FF => read_pokey(hw, 1, a),
        _ => 0,
    }
}

/// A write to them.
pub fn write_duel(hw: &mut Hw, a: u16, v: u8) {
    match a {
        0x0C00 => {
            hw.draw();
            hw.avg.set_flip(v & 0x40 == 0, v & 0x80 == 0);
        }
        0x0C80 => hw.go(),
        0x0D80 => hw.halt(),
        0x0E00 => hw.irq = false,
        0x0E80 => hw.earom.control(v),
        0x0F00..=0x0F3F => hw.earom.write(a, v),
        0x1000..=0x13FF => hw.pokey(0).write(a, v),
        0x1400..=0x17FF => hw.pokey(1).write(a, v),
        _ => {}
    }
}

/// Sets the switches for a frame.
pub fn set_inputs(hw: &mut Hw, input: &FrameInput, config: &DriverConfig) {
    let pads = &input.pads;
    let over = |chosen: u8, set: u8| if chosen != 0 { chosen } else { set };
    let start = |p: usize| pads[p].has(ArcadePad::START);
    hw.ports[COINS] = 0x2C
        | bit(0x01, !pads[1].has(ArcadePad::COIN))
        | bit(0x02, !pads[0].has(ArcadePad::COIN))
        | bit(0x10, !input.service_active);
    let free = bit(0x02, config.free_play);
    // A ship's fire, thrust and shield.
    let thrust = |p: usize| held(input, p, ArcadePad::BTN2) || input.triggers[p][1] > 40;
    let shield = |p: usize| held(input, p, ArcadePad::BTN3) || input.triggers[p][0] > 40;
    match hw.game {
        Game::BlackWidow => {
            // Two players take turns: the second player's pad plays too.
            let mut on = [0u8; 2];
            for p in 0..2 {
                let axes = input.axes[p];
                let pad = |buttons: [u16; 4]| buttons.map(|b| held(input, p, b));
                let moves =
                    pad([ArcadePad::UP, ArcadePad::DOWN, ArcadePad::LEFT, ArcadePad::RIGHT]);
                let aims =
                    pad([ArcadePad::BTN4, ArcadePad::BTN1, ArcadePad::BTN3, ArcadePad::BTN2]);
                for (n, (sticks, buttons)) in
                    [(ways(axes[0], axes[1]), moves), (ways(axes[2], axes[3]), aims)]
                        .iter()
                        .enumerate()
                {
                    for (i, mask) in [8, 4, 2, 1].into_iter().enumerate() {
                        on[n] |= bit(mask, sticks[i] || buttons[i]);
                    }
                }
            }
            hw.ports[STICK] = !on[0];
            hw.ports[SECOND] = !(on[1] | bit(0x20, start(0)) | bit(0x40, start(1)));
            hw.ports[DSW0] = over(input.dip_a, free);
            hw.ports[DSW1] = over(input.dip_b, 0x11);
        }
        Game::Gravitar => {
            let any = |f: &dyn Fn(usize) -> bool| f(0) || f(1);
            hw.ports[STICK] = !(bit(0x01, any(&shield))
                | bit(0x02, any(&|p| held(input, p, ArcadePad::BTN1)))
                | bit(0x04, any(&|p| right(input, p)))
                | bit(0x08, any(&|p| left(input, p)))
                | bit(0x10, any(&thrust)));
            hw.ports[SECOND] = !(bit(0x20, start(0)) | bit(0x40, start(1)));
            hw.ports[DSW0] = over(input.dip_a, 0x04);
            hw.ports[DSW1] = over(input.dip_b, free);
        }
        _ => {
            let ship = |p: usize| {
                bit(0x01, left(input, p))
                    | bit(0x02, right(input, p))
                    | bit(0x04, held(input, p, ArcadePad::BTN1))
                    | bit(0x08, shield(p))
                    | bit(0x10, thrust(p))
            };
            // The cabinet has one start button and one that chooses the game.
            let select = start(1) || held(input, 0, ArcadePad::BTN4);
            hw.ports[STICK] = ship(0) | bit(0x20, start(0)) | bit(0x40, select);
            hw.ports[SECOND] = ship(1);
            hw.ports[DSW0] = over(input.dip_a, 0x01);
            hw.ports[DSW1] = over(input.dip_b, free);
            hw.ports[DSW2] = 0x0F;
        }
    }
}

/// The controls.
pub fn hints(game: Game) -> Vec<ControlHint> {
    if game == Game::BlackWidow {
        return vec![
            ("Left stick, D-pad", "move"),
            ("Right stick", "fire that way"),
            ("Left stick + Start", "begin"),
            ("Y, A, X, B", "fire up, down, left, right"),
        ];
    }
    let mut out = vec![
        ("Left stick, D-pad", "turn"),
        ("A", "fire"),
        ("B or R2", "thrust"),
        ("X or L2", if game == Game::Gravitar { "shield and tractor beam" } else { "shield" }),
    ];
    if game == Game::SpaceDuel {
        out.push(("Y", "choose the game"));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_pokey_is_clipped_and_the_first_is_not() {
        let peak = |first: i16, second: i16| {
            let mut amps = Amps::new(false);
            let square = |v: i16| (0..5400).map(|i| if i / 500 % 2 == 0 { v } else { 0 }).collect();
            let (a, b): (Vec<i16>, Vec<i16>) = (square(first), square(second));
            amps.mix(&a, &b)[2700..].iter().map(|s| i32::from(*s).abs()).max().unwrap()
        };
        assert!(peak(10_000, 0) > 19 * peak(1_000, 0) / 2);
        assert!(peak(0, 20_000) < peak(0, 10_000) * 11 / 10);
        assert!(peak(0, 10_000) > 18_000);
    }
}
