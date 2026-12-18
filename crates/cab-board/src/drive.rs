//! One gamepad layout for every driving game, and the hints the menu shows for it.
//!
//! The left stick's X steers (the D-pad's left and right are full lock). R2 is the gas and L2
//! the brake, both as far as they are pulled; A and B are the same pedals pressed fully. R1
//! and L1 shift up and down, like paddles. A two-position (Low/High) shifter changes on each
//! press of R1, and L1 puts it in Low. The cabinet's other buttons (turbo, view, horn and so
//! on) are X, then Y, and in a game without a brake B and then L2 as well. The D-pad's up and
//! down do nothing, so that a thumb on the D-pad never
//! shifts or brakes. Bikes and other vehicles with a handlebar, a throttle and a brake follow
//! it too. Each driving board reads [`Drive`] once per frame and maps it to its own ports.

use crate::{ArcadePad, ControlHint, FrameInput};
use forge_state::{StateIo, Stateful};

/// Pedal pressure (`0..=255`) at which a pedal that the board reads as a switch is down.
pub const PEDAL_DOWN: u8 = 64;

/// How stick and trigger readings become steering and pedals: the core settings Steering Dead
/// Zone, Steering Range and Pedal Dead Zone. `cabemu-core` hands it to every board in each
/// [`FrameInput`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriveTuning {
    /// Stick travel read as straight ahead, in percent of full travel (`0..=20`).
    pub steer_dead_zone_pct: u8,
    /// Stick travel that reaches full lock, in percent of full travel (`50..=100`).
    pub steer_range_pct: u8,
    /// Trigger travel read as released, in percent (`0..=20`). A pedal that a board reads as a
    /// switch is down from [`PEDAL_DOWN`] of what is left above it.
    pub pedal_dead_zone_pct: u8,
}

impl Default for DriveTuning {
    fn default() -> Self {
        Self { steer_dead_zone_pct: 3, steer_range_pct: 100, pedal_dead_zone_pct: 4 }
    }
}

impl DriveTuning {
    /// The stick's X as steering, `-32767..=32767`: zero inside the dead zone, full lock from
    /// the range on, and in between in proportion.
    #[must_use]
    pub fn steer(self, stick: i16) -> i16 {
        let dead = 32767 * i32::from(self.steer_dead_zone_pct.min(20)) / 100;
        let full = (32767 * i32::from(self.steer_range_pct.clamp(50, 100)) / 100).max(dead + 1);
        let travel = i32::from(stick.unsigned_abs().min(32767));
        if travel <= dead {
            return 0;
        }
        let lock = ((travel - dead) * 32767 / (full - dead)).min(32767);
        (if stick < 0 { -lock } else { lock }) as i16
    }

    /// A trigger's pressure as a pedal, `0..=255`: zero inside the dead zone, and the rest of
    /// its travel spread over the whole pedal.
    #[must_use]
    pub fn pedal(self, trigger: u8) -> u8 {
        let dead = 255 * u32::from(self.pedal_dead_zone_pct.min(20)) / 100;
        let level = u32::from(trigger);
        if level <= dead { 0 } else { ((level - dead) * 255 / (255 - dead)) as u8 }
    }
}

impl Stateful for DriveTuning {
    fn state(&mut self, io: &mut StateIo) {
        self.steer_dead_zone_pct.state(io);
        self.steer_range_pct.state(io);
        self.pedal_dead_zone_pct.state(io);
    }
}

/// One player's driving controls for a frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drive {
    /// Steering, `-32767..=32767`, right above zero.
    pub steer: i16,
    /// Gas pedal, `0..=255`: R2, or A for all of it.
    pub gas: u8,
    /// Brake pedal, `0..=255`: L2, or B for all of it.
    pub brake: u8,
    /// Gear up (R1) is held.
    pub gear_up: bool,
    /// Gear down (L1) is held.
    pub gear_down: bool,
    /// The cabinet's other buttons in order: X, Y, and for a game without a brake pedal B and
    /// L2 (pulled past [`PEDAL_DOWN`]).
    pub extra: [bool; 4],
}

impl Drive {
    /// Reads player `player`'s driving controls.
    #[must_use]
    pub fn read(input: &FrameInput, player: usize) -> Self {
        let pad = input.pads[player];
        let [l2, r2] = input.triggers[player];
        let tuning = input.drive;
        let (l2, r2) = (tuning.pedal(l2), tuning.pedal(r2));
        let steer = match (pad.has(ArcadePad::LEFT), pad.has(ArcadePad::RIGHT)) {
            (true, false) => -32767,
            (false, true) => 32767,
            _ => tuning.steer(input.axes[player][0]),
        };
        let full = |button: u16, trigger: u8| if pad.has(button) { 255 } else { trigger };
        Self {
            steer,
            gas: full(ArcadePad::BTN1, r2),
            brake: full(ArcadePad::BTN2, l2),
            gear_up: pad.has(ArcadePad::BTN6),
            gear_down: pad.has(ArcadePad::BTN5),
            extra: [
                pad.has(ArcadePad::BTN3),
                pad.has(ArcadePad::BTN4),
                pad.has(ArcadePad::BTN2),
                l2 >= PEDAL_DOWN,
            ],
        }
    }

    /// Steering on a scale that reads `left` at full left lock and `right` at full right lock
    /// (either may be the larger), the middle of them centred.
    #[must_use]
    pub fn steer_in(self, left: u8, right: u8) -> u8 {
        let (left, right) = (i32::from(left), i32::from(right));
        let at = i32::from(self.steer) + 32767;
        (left + (right - left) * at / 65534).clamp(0, 255) as u8
    }

    /// The gas pedal on a scale from `rest` (released) to `full` (pressed fully).
    #[must_use]
    pub fn gas_in(self, rest: u8, full: u8) -> u8 {
        pedal(self.gas, rest, full)
    }

    /// The brake pedal on a scale from `rest` (released) to `full` (pressed fully).
    #[must_use]
    pub fn brake_in(self, rest: u8, full: u8) -> u8 {
        pedal(self.brake, rest, full)
    }

    /// The gas pedal, on a board that reads it as a switch.
    #[must_use]
    pub const fn gas_on(self) -> bool {
        self.gas >= PEDAL_DOWN
    }

    /// The brake pedal, on a board that reads it as a switch.
    #[must_use]
    pub const fn brake_on(self) -> bool {
        self.brake >= PEDAL_DOWN
    }

    /// Steering held to the left, on a board that reads the wheel as switches.
    #[must_use]
    pub const fn left_on(self) -> bool {
        self.steer < -(32767 / 4)
    }

    /// Steering held to the right, on a board that reads the wheel as switches.
    #[must_use]
    pub const fn right_on(self) -> bool {
        self.steer > 32767 / 4
    }
}

/// A pedal's pressure (`0..=255`) on a scale from `rest` to `full`.
#[must_use]
pub fn pedal(level: u8, rest: u8, full: u8) -> u8 {
    let (rest, full) = (i32::from(rest), i32::from(full));
    (rest + (full - rest) * i32::from(level) / 255).clamp(0, 255) as u8
}

/// A two-position (Low/High) shifter: each press of R1 moves it to the other gear, and L1
/// puts it in Low. It is part of the board's state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LowHigh {
    high: bool,
    held: bool,
}

impl LowHigh {
    /// Follows this frame's buttons.
    pub fn step(&mut self, drive: Drive) {
        if drive.gear_up && !self.held {
            self.high = !self.high;
        }
        self.held = drive.gear_up;
        if drive.gear_down {
            self.high = false;
        }
    }

    /// Whether it is in High.
    #[must_use]
    pub const fn high(self) -> bool {
        self.high
    }

    /// Back in Low, as at power-on.
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

impl Stateful for LowHigh {
    fn state(&mut self, io: &mut StateIo) {
        self.high.state(io);
        self.held.state(io);
    }
}

/// The game's shifter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shifter {
    /// None.
    None,
    /// Gear up and gear down: R1 and L1.
    UpDown,
    /// Low and High: R1 changes it, L1 is Low.
    LowHigh,
}

/// The first hint of every driving game, which tells a driving board from others.
pub const STEER_HINT: ControlHint = ("Left stick", "steer");

/// The menu's hints for a driving game: steering, the pedals (`brake` when it has one), the
/// shifter and the cabinet's other buttons, which are X, Y, and without a brake B and L2.
#[must_use]
pub fn hints(shifter: Shifter, brake: bool, extras: &[&'static str]) -> Vec<ControlHint> {
    let mut out = vec![STEER_HINT, ("R2 or A", "gas")];
    if brake {
        out.push(("L2 or B", "brake"));
    }
    match shifter {
        Shifter::None => {}
        Shifter::UpDown => out.push(("R1 / L1", "gear up / down")),
        Shifter::LowHigh => out.extend([("R1", "gear Low / High"), ("L1", "Low gear")]),
    }
    debug_assert!(extras.len() <= if brake { 2 } else { 4 }, "B and L2 are the brake");
    out.extend(["X", "Y", "B", "L2"].into_iter().zip(extras.iter().copied()));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A frame's input with no dead zones, so that stick and triggers read as they are.
    fn input(bits: u16, stick: i16, triggers: [u8; 2]) -> FrameInput {
        let drive =
            DriveTuning { steer_dead_zone_pct: 0, steer_range_pct: 100, pedal_dead_zone_pct: 0 };
        let mut input = FrameInput { drive, ..FrameInput::default() };
        input.pads[0] = ArcadePad(bits);
        input.axes[0][0] = stick;
        input.triggers[0] = triggers;
        input
    }

    #[test]
    fn the_stick_steers_and_the_d_pad_is_full_lock() {
        assert_eq!(Drive::read(&input(0, 20_000, [0, 0]), 0).steer, 20_000);
        assert_eq!(Drive::read(&input(0, i16::MIN, [0, 0]), 0).steer, -32767);
        assert_eq!(Drive::read(&input(ArcadePad::LEFT, 20_000, [0, 0]), 0).steer, -32767);
        let right = Drive::read(&input(ArcadePad::RIGHT, 0, [0, 0]), 0);
        assert_eq!((right.steer_in(0x20, 0xE0), right.steer_in(0xE0, 0x20)), (0xE0, 0x20));
        assert_eq!(Drive::default().steer_in(0x20, 0xE0), 0x80);
    }

    #[test]
    fn the_dead_zones_read_as_rest_and_the_range_reaches_full_lock_sooner() {
        let tuning = DriveTuning::default();
        assert_eq!((tuning.steer(900), tuning.steer(-900)), (0, 0));
        assert_eq!(tuning.steer(32767), 32767);
        assert!(tuning.steer(16384) > 15000 && tuning.steer(16384) < 16384);
        let short = DriveTuning { steer_range_pct: 50, ..tuning };
        assert_eq!((short.steer(16384), short.steer(-30000)), (32767, -32767));
        assert_eq!((tuning.pedal(10), tuning.pedal(11), tuning.pedal(255)), (0, 1, 255));
        let mut frame = input(0, 900, [9, 255]);
        frame.drive = tuning;
        let d = Drive::read(&frame, 0);
        assert_eq!((d.steer, d.gas, d.brake, d.gas_on()), (0, 255, 0, true));
    }

    #[test]
    fn the_saved_layout_of_the_tuning_is_three_bytes() {
        let mut probe = StateIo::probe();
        DriveTuning::default().state(&mut probe);
        assert_eq!(probe.shape(), "1,1,1,");
    }

    #[test]
    fn triggers_are_the_pedals_a_and_b_press_them_fully_and_up_and_down_do_nothing() {
        let d = Drive::read(&input(0, 0, [40, 200]), 0);
        assert_eq!((d.gas, d.brake), (200, 40));
        let d = Drive::read(&input(ArcadePad::BTN1 | ArcadePad::BTN2, 0, [0, 0]), 0);
        assert_eq!((d.gas, d.brake, d.gas_in(0xEF, 0x10)), (255, 255, 0x10));
        let d = Drive::read(&input(ArcadePad::UP | ArcadePad::DOWN, 0, [0, 0]), 0);
        assert_eq!(d, Drive::default());
        assert_eq!(pedal(128, 0x38, 0xB8), 0x78);
    }

    #[test]
    fn r1_changes_a_low_high_shifter_once_per_press_and_l1_puts_it_in_low() {
        let mut gear = LowHigh::default();
        let r1 = Drive::read(&input(ArcadePad::BTN6, 0, [0, 0]), 0);
        let l1 = Drive::read(&input(ArcadePad::BTN5, 0, [0, 0]), 0);
        gear.step(r1);
        gear.step(r1);
        assert!(gear.high());
        gear.step(Drive::default());
        gear.step(r1);
        assert!(!gear.high());
        gear.step(Drive::default());
        gear.step(r1);
        gear.step(l1);
        assert!(!gear.high());
    }

    #[test]
    fn the_saved_layout_of_a_low_high_lever_is_the_two_flags_boards_kept_before() {
        let mut probe = StateIo::probe();
        let mut gear = LowHigh::default();
        gear.state(&mut probe);
        let mut old = (false, false);
        let mut old_probe = StateIo::probe();
        old.0.state(&mut old_probe);
        old.1.state(&mut old_probe);
        assert_eq!(probe.shape(), old_probe.shape());
        gear.step(Drive { gear_up: true, ..Drive::default() });
        let mut io = StateIo::save();
        gear.state(&mut io);
        let mut back = LowHigh::default();
        back.state(&mut StateIo::load(io.into_bytes()));
        assert_eq!(back, gear);
    }

    #[test]
    fn the_standard_hints_name_as_many_buttons_as_the_game_has() {
        assert_eq!(crate::standard_hints(0), [("Left stick, D-pad", "move")]);
        assert_eq!(crate::standard_hints(2)[1], ("A, B", "buttons 1, 2"));
        assert_eq!(crate::standard_hints(9)[1], ("A, B, X, Y, L1, R1", "buttons 1 to 6"));
    }

    #[test]
    fn hints_name_each_control_once() {
        let h = hints(Shifter::UpDown, true, &["turbo"]);
        assert_eq!(h.last(), Some(&("X", "turbo")));
        assert_eq!(h.len(), 5);
        assert_eq!(hints(Shifter::LowHigh, false, &[]).len(), 4);
    }
}
