//! A stand-in for System FL's C75 where the i960 meets it: the controls, the coins and the sign
//! that the C75 runs, in the RAM the two share. The C75's own program is in the chip and is not
//! used; what is here rests on what Final Lap R's and Speed Racer's i960 programs read and write
//! there (see `docs/hw/wave5-racers.md`). The C352 is left alone, so the games are silent.

use cab_board::drive::{Drive, LowHigh};
use forge_state::{StateIo, Stateful};

use crate::{ArcadePad, FrameInput};

/// Offsets in the shared RAM, as the i960 sees it from 0x30284000.
mod at {
    /// Bit 7 is set while the C75 writes the controls; bits 2 and 3 are the test switch and
    /// the service button.
    pub const STATUS: usize = 0x6000;
    /// The switches of the panel, a bit each, set while pressed.
    pub const PANEL: usize = 0x6003;
    /// The cabinet's buttons, a bit each, set while pressed.
    pub const BUTTONS: usize = 0x6005;
    /// The A/D converter's eight channels, a byte every second byte.
    pub const ANALOG: usize = 0x600A;
    /// Coins counted at each of the two slots, 16 bits each.
    pub const COINS: usize = 0x601E;
    /// The coin switches as they are, low while closed: bit 5 the first, bit 4 the second.
    pub const SWITCHES: usize = 0x60B8;
}

/// Bits of [`at::STATUS`].
const BUSY: u8 = 0x80;
const TEST: u8 = 0x04;
const SERVICE: u8 = 0x08;
/// The gear lever of [`at::PANEL`] in High.
const HIGH_GEAR: u8 = 0x10;
/// [`at::BUTTONS`]: Speed Racer's jump (and start) and its buttons A, B and C.
const JUMP: u8 = 0x80;
const BUTTON_A: u8 = 0x20;
const BUTTON_B: u8 = 0x40;
const BUTTON_C: u8 = 0x10;
/// The A/D channels of the wheel, the brake and the gas pedal; the others read 0xFF.
const WHEEL: usize = 5;
const BRAKE: usize = 6;
const GAS: usize = 7;

/// The cabinet the C75 reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cabinet {
    /// Final Lap R: wheel, gas, brake and a Low/High lever.
    FinalLap,
    /// Speed Racer: wheel, gas, the jump (which is also the start) and buttons A, B and C, the
    /// gizmo, the cutter and the defense.
    SpeedRacer,
}

/// What the C75 keeps between frames.
pub struct C75 {
    cabinet: Cabinet,
    coins: [u16; 2],
    coin_held: [bool; 2],
    gear: LowHigh,
}

impl C75 {
    /// The C75 of `cabinet`, as at power on.
    pub fn new(cabinet: Cabinet) -> Self {
        Self { cabinet, coins: [0; 2], coin_held: [false; 2], gear: LowHigh::default() }
    }

    /// The cabinet it reads.
    pub const fn cabinet(&self) -> Cabinet {
        self.cabinet
    }

    /// As at power on.
    pub fn reset(&mut self) {
        *self = Self::new(self.cabinet);
    }

    /// Writes this frame's controls and marks the C75 busy; [`Self::done`] ends it.
    pub fn update(&mut self, share: &mut [u8], input: &FrameInput) {
        let pad = input.pads[0];
        let mut drive = Drive::read(input, 0);
        let start = pad.has(ArcadePad::START);
        for (slot, p) in [0, 1].into_iter().enumerate() {
            let held = input.pads[p].has(ArcadePad::COIN);
            if held && !self.coin_held[slot] {
                self.coins[slot] = self.coins[slot].wrapping_add(1);
            }
            self.coin_held[slot] = held;
        }
        let test = input.service_active || pad.has(ArcadePad::TEST);
        let service = pad.has(ArcadePad::SERVICE);
        let bit = |on: bool, b: u8| if on { b } else { 0 };
        share[at::STATUS] = BUSY | bit(test, TEST) | bit(service, SERVICE);
        let mut analog = [0xFF; 8];
        match self.cabinet {
            Cabinet::FinalLap => {
                // The game starts from the gas pedal, and its fifth button freezes it.
                if start {
                    drive.gas = 0xFF;
                }
                self.gear.step(drive);
                share[at::PANEL] = bit(self.gear.high(), HIGH_GEAR);
                share[at::BUTTONS] = 0;
                analog[BRAKE] = drive.brake_in(0x00, 0xFF);
            }
            Cabinet::SpeedRacer => {
                let [x, y, b, l2] = drive.extra;
                share[at::PANEL] = 0;
                share[at::BUTTONS] =
                    bit(start || x, JUMP) | bit(y, BUTTON_A) | bit(b, BUTTON_B) | bit(l2, BUTTON_C);
            }
        }
        analog[WHEEL] = drive.steer_in(0x01, 0xFF);
        analog[GAS] = drive.gas_in(0x00, 0xFF);
        for (n, v) in analog.into_iter().enumerate() {
            share[at::ANALOG + 2 * n] = v;
        }
        for (n, count) in self.coins.into_iter().enumerate() {
            share[at::COINS + 2 * n..][..2].copy_from_slice(&count.to_le_bytes());
        }
        share[at::SWITCHES] = !(bit(self.coin_held[0], 0x20) | bit(self.coin_held[1], 0x10));
    }

    /// The controls are written.
    pub fn done(share: &mut [u8]) {
        share[at::STATUS] &= !BUSY;
    }
}

impl Stateful for C75 {
    fn state(&mut self, io: &mut StateIo) {
        self.coins.state(io);
        self.coin_held.state(io);
        self.gear.state(io);
    }
}

#[cfg(test)]
mod tests {
    use cab_board::drive::DriveTuning;

    use super::*;

    fn input(bits: u16, steer: i16) -> FrameInput {
        let drive =
            DriveTuning { steer_dead_zone_pct: 0, steer_range_pct: 100, pedal_dead_zone_pct: 0 };
        let mut input = FrameInput { drive, ..FrameInput::default() };
        input.pads[0] = ArcadePad(bits);
        input.axes[0][0] = steer;
        input
    }

    fn update(c75: &mut C75, share: &mut [u8], bits: u16, steer: i16) {
        c75.update(share, &input(bits, steer));
        C75::done(share);
    }

    #[test]
    fn the_c75_is_busy_only_while_it_writes_the_controls() {
        let (mut c75, mut share) = (C75::new(Cabinet::FinalLap), vec![0; 0x8000]);
        c75.update(&mut share, &input(0, 0));
        assert_eq!(share[at::STATUS] & BUSY, BUSY);
        C75::done(&mut share);
        assert_eq!(share[at::STATUS], 0);
    }

    #[test]
    fn each_press_of_coin_counts_one_coin_at_its_slot() {
        let (mut c75, mut share) = (C75::new(Cabinet::SpeedRacer), vec![0; 0x8000]);
        for bits in [ArcadePad::COIN, ArcadePad::COIN, 0, ArcadePad::COIN] {
            update(&mut c75, &mut share, bits, 0);
        }
        assert_eq!(share[at::COINS..at::COINS + 4], [2, 0, 0, 0]);
        assert_eq!(share[at::SWITCHES], !0x20);
    }

    #[test]
    fn the_wheel_reads_0x80_straight_ahead_and_higher_to_the_right() {
        let (mut c75, mut share) = (C75::new(Cabinet::FinalLap), vec![0; 0x8000]);
        let wheel = at::ANALOG + 2 * WHEEL;
        for (steer, level) in [(0, 0x80), (32767, 0xFF), (-32767, 0x01)] {
            update(&mut c75, &mut share, 0, steer);
            assert_eq!(share[wheel], level);
        }
        update(&mut c75, &mut share, ArcadePad::LEFT, 0);
        assert_eq!(share[wheel], 0x01);
    }

    #[test]
    fn final_lap_starts_from_the_gas_and_shifts_with_r1() {
        let (mut c75, mut share) = (C75::new(Cabinet::FinalLap), vec![0; 0x8000]);
        update(&mut c75, &mut share, ArcadePad::START, 0);
        assert_eq!(share[at::ANALOG + 2 * GAS], 0xFF);
        assert_eq!(share[at::BUTTONS], 0, "the fifth button freezes the game");
        update(&mut c75, &mut share, ArcadePad::BTN6, 0);
        assert_eq!(share[at::PANEL], HIGH_GEAR);
        update(&mut c75, &mut share, ArcadePad::BTN5, 0);
        assert_eq!(share[at::PANEL], 0);
    }

    #[test]
    fn speed_racer_jumps_with_x_or_start_and_has_buttons_on_y_b_and_l2() {
        let (mut c75, mut share) = (C75::new(Cabinet::SpeedRacer), vec![0; 0x8000]);
        for (bits, bit) in [
            (ArcadePad::START, JUMP),
            (ArcadePad::BTN3, JUMP),
            (ArcadePad::BTN4, BUTTON_A),
            (ArcadePad::BTN2, BUTTON_B),
        ] {
            update(&mut c75, &mut share, bits, 0);
            assert_eq!(share[at::BUTTONS], bit);
        }
        let mut l2 = input(0, 0);
        l2.triggers[0] = [255, 0];
        c75.update(&mut share, &l2);
        assert_eq!(share[at::BUTTONS], BUTTON_C);
        assert_eq!(share[at::ANALOG + 2 * GAS], 0);
    }

    #[test]
    fn a_savestate_keeps_the_coins_and_the_gear() {
        let (mut c75, mut share) = (C75::new(Cabinet::FinalLap), vec![0; 0x8000]);
        update(&mut c75, &mut share, ArcadePad::COIN | ArcadePad::BTN6, 0);
        let mut io = StateIo::save();
        c75.state(&mut io);
        let saved = io.into_bytes();
        let mut other = C75::new(Cabinet::FinalLap);
        other.state(&mut StateIo::load(saved));
        update(&mut other, &mut share, ArcadePad::COIN, 0);
        assert_eq!(share[at::COINS], 1, "the coin was still held");
        assert_eq!(share[at::PANEL], HIGH_GEAR);
    }
}
