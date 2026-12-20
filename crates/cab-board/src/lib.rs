//! What every cabemu board shares: the driver trait, input and configuration types, the
//! frame grid, the Z80's power-on state, the 68000's reset, resistor networks, tracing, the SP0250 and
//! the self-test board.
//! Each family of boards is a crate of its own; `cab-drivers` lists them all.
#![forbid(unsafe_code)]

/// Built with the development switch `dyn-bus`: never published or measured.
pub const DYN_BUS: bool = cfg!(feature = "dyn-bus");

pub mod beam;
pub mod bsmt;
pub mod drive;
pub mod dvg;
pub mod frame;
pub mod gun;
pub mod m68k;
pub mod mos6502;
pub mod ports;
pub mod registry;
pub mod resnet;
pub mod rotary;
pub mod slapstic;
pub mod sp0250;
pub mod strokes;
pub mod test_board;
pub mod trace;
pub mod z80;

use cab_rom::RomSetDesc;
use forge_state::{StateIo, Stateful};

/// Per-player digital arcade stick and button bitmask.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ArcadePad(pub u16);

impl ArcadePad {
    /// Stick up.
    pub const UP: u16 = 1 << 0;
    /// Stick down.
    pub const DOWN: u16 = 1 << 1;
    /// Stick left.
    pub const LEFT: u16 = 1 << 2;
    /// Stick right.
    pub const RIGHT: u16 = 1 << 3;
    /// Action button 1 (Light Punch / A / Fire).
    pub const BTN1: u16 = 1 << 4;
    /// Action button 2 (Medium Punch / B / Jump).
    pub const BTN2: u16 = 1 << 5;
    /// Action button 3 (Heavy Punch / C).
    pub const BTN3: u16 = 1 << 6;
    /// Action button 4 (Light Kick / D).
    pub const BTN4: u16 = 1 << 7;
    /// Action button 5 (Medium Kick).
    pub const BTN5: u16 = 1 << 8;
    /// Action button 6 (Heavy Kick).
    pub const BTN6: u16 = 1 << 9;
    /// Player Start button.
    pub const START: u16 = 1 << 10;
    /// Coin chute switch.
    pub const COIN: u16 = 1 << 11;
    /// Cabinet Service / Credit switch.
    pub const SERVICE: u16 = 1 << 12;
    /// Cabinet Test / Diagnostic switch.
    pub const TEST: u16 = 1 << 13;

    /// Returns `true` when all bits in `mask` are asserted.
    #[inline]
    #[must_use]
    pub const fn has(self, mask: u16) -> bool {
        (self.0 & mask) == mask
    }
}

/// Normalized pointer, trackball, spinner, and light-gun state for one frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PointerInput {
    /// Normalized horizontal screen coordinate (`0.0..=1.0`).
    pub x: f32,
    /// Normalized vertical screen coordinate (`0.0..=1.0`).
    pub y: f32,
    /// Horizontal motion delta since the previous frame (sensitivity-scaled).
    pub dx: f32,
    /// Vertical motion delta since the previous frame (sensitivity-scaled).
    pub dy: f32,
    /// Primary button / light-gun trigger held.
    pub left: bool,
    /// Secondary button / reload / off-screen shot held.
    pub right: bool,
    /// Whether the pointer is inside the active display area.
    pub on_screen: bool,
}

/// Complete deterministic input snapshot delivered to a board driver at frame start.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FrameInput {
    /// Up to 4 players of digital arcade controls.
    pub pads: [ArcadePad; 4],
    /// Up to 4 players of 4 analog axes (`-32767..=32767`, sensitivity-scaled).
    /// Order: `[left_x, left_y, right_x, right_y]` with right and up above zero.
    pub axes: [[i16; 4]; 4],
    /// Up to 4 players of analog trigger pressures (`0..=255`): `[L2, R2]`.
    /// Active when fighting-game `button_macros` is disabled (default).
    pub triggers: [[u8; 2]; 4],
    /// Pointer / trackball / spinner / light-gun state.
    pub pointer: PointerInput,
    /// Each player's light gun, aimed by `cabemu-core` (centred and idle on boards without guns).
    pub guns: [gun::GunInput; 4],
    /// How sticks and triggers become steering and pedals (`drive::Drive`), from core settings.
    pub drive: drive::DriveTuning,
    /// Hardware DIP switch bank A (active override byte).
    pub dip_a: u8,
    /// Hardware DIP switch bank B (active override byte).
    pub dip_b: u8,
    /// Effective cabinet Service / Test mode trigger evaluated from core settings.
    pub service_active: bool,
}

impl FrameInput {
    /// The left stick of player `p` as D-pad buttons, in eight equal ways from 40% on.
    #[must_use]
    pub fn left_stick_as_pad(&self, p: usize) -> ArcadePad {
        const PUSHED: f32 = 13_107.0;
        const TAN_22: f32 = 0.414;
        let [x, y] = [self.axes[p][0], self.axes[p][1]].map(f32::from);
        if x * x + y * y < PUSHED * PUSHED {
            return ArcadePad(0);
        }
        let way = |v: f32, other: f32, less: u16, more: u16| match v.abs() > TAN_22 * other.abs() {
            true if v > 0.0 => more,
            true => less,
            false => 0,
        };
        ArcadePad(
            way(x, y, ArcadePad::LEFT, ArcadePad::RIGHT)
                | way(y, x, ArcadePad::DOWN, ArcadePad::UP),
        )
    }

    /// How far a dial or ball turns in this frame for axis `a` of player `p`: `full` counts at the
    /// stick's end, less nearer its middle, in proportion.
    #[must_use]
    pub fn axis_turn(&self, p: usize, a: usize, full: i32) -> i32 {
        let v = i32::from(self.axes[p][a]);
        if v.abs() < 3_277 { 0 } else { (v * full + v.signum() * 16_383) / 32_767 }
    }
}

/// Hardware jumper / BIOS region selection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Region {
    /// Follow the loaded ROM set's native region.
    #[default]
    Auto,
    /// World / Export jumper.
    World,
    /// North America / USA jumper.
    Usa,
    /// Japan jumper.
    Japan,
    /// Europe jumper.
    Europe,
}

impl Region {
    /// Menu labels matching [`Self::from_index`] and [`Self::to_index`].
    pub const CHOICES: [&str; 5] = ["Auto", "World", "USA", "Japan", "Europe"];

    /// Converts a menu index into a [`Region`] (unknown values default to [`Self::Auto`]).
    #[inline]
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::World,
            2 => Self::Usa,
            3 => Self::Japan,
            4 => Self::Europe,
            _ => Self::Auto,
        }
    }

    /// Returns the menu index (`0..=4`).
    #[inline]
    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::Auto => 0,
            Self::World => 1,
            Self::Usa => 2,
            Self::Japan => 3,
            Self::Europe => 4,
        }
    }
}

impl Stateful for Region {
    fn state(&mut self, io: &mut StateIo) {
        let mut idx = self.to_index() as u8;
        idx.state(io);
        if io.loading() {
            *self = Self::from_index(usize::from(idx));
        }
    }
}

/// Board DIP / Soft-DIP difficulty preference.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Difficulty {
    /// Use the PCB's factory default DIP setting.
    #[default]
    Default,
    /// Easiest setting supported by the board.
    Easiest,
    /// Easy setting.
    Easy,
    /// Normal / standard arcade difficulty.
    Normal,
    /// Hard setting.
    Hard,
    /// Hardest setting supported by the board.
    Hardest,
}

impl Difficulty {
    /// Menu labels matching [`Self::from_index`] and [`Self::to_index`].
    pub const CHOICES: [&str; 6] =
        ["Hardware Default", "Easiest", "Easy", "Normal", "Hard", "Hardest"];

    /// Converts a menu index into a [`Difficulty`] (unknown values default to [`Self::Default`]).
    #[inline]
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Easiest,
            2 => Self::Easy,
            3 => Self::Normal,
            4 => Self::Hard,
            5 => Self::Hardest,
            _ => Self::Default,
        }
    }

    /// Returns the menu index (`0..=5`).
    #[inline]
    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::Default => 0,
            Self::Easiest => 1,
            Self::Easy => 2,
            Self::Normal => 3,
            Self::Hard => 4,
            Self::Hardest => 5,
        }
    }
}

impl Stateful for Difficulty {
    fn state(&mut self, io: &mut StateIo) {
        let mut idx = self.to_index() as u8;
        idx.state(io);
        if io.loading() {
            *self = Self::from_index(usize::from(idx));
        }
    }
}

/// Hardware configuration passed from `cabemu-core` to an [`ArcadeDriver`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DriverConfig {
    /// Hardware jumper / BIOS region.
    pub region: Region,
    /// Whether Free Play DIP / Soft-DIP override is active.
    pub free_play: bool,
    /// Difficulty DIP / Soft-DIP preference.
    pub difficulty: Difficulty,
    /// Generic DIP switch bank A value (`0..=255`).
    pub dip_a: u8,
    /// Generic DIP switch bank B value (`0..=255`).
    pub dip_b: u8,
    /// Main CPU speed multiplier in percent (`100` = exact stock hardware).
    pub cpu_speed_percent: u32,
    /// Skip power-on self-test via deterministic warmup frames when `true`.
    pub fast_boot: bool,
    /// Pointer / analog sensitivity percentage (`25..=300`, `100` = unity).
    pub analog_sensitivity_pct: u16,
    /// Which path runs the main processor (a developer option).
    pub cpu: CpuMode,
}

impl Default for DriverConfig {
    fn default() -> Self {
        Self {
            region: Region::Auto,
            free_play: false,
            difficulty: Difficulty::Default,
            dip_a: 0,
            dip_b: 0,
            cpu_speed_percent: 100,
            fast_boot: false,
            analog_sensitivity_pct: 100,
            cpu: CpuMode::Fast,
        }
    }
}

/// Which path runs a board's main processor. A developer option, never a player's: every path
/// gives the same frames, sound and memory, and they differ only in speed. Not kept in
/// savestates, which move freely between them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CpuMode {
    /// The fastest path the host has: compiled code where the processor has a recompiler that
    /// runs here, else the interpreter with its idle-loop skip.
    #[default]
    Fast,
    /// The interpreter with its idle-loop skip, as on WebAssembly.
    Interpreter,
    /// The interpreter alone: every instruction is run, idle loops too.
    Plain,
}

/// A control on the gamepad and what it does in the game, such as `("R2 or A", "gas")`.
pub type ControlHint = (&'static str, &'static str);

/// The controls coin and start, which every game has.
pub const COIN_START_HINTS: [ControlHint; 2] = [("Select", "coin"), ("Start", "start")];

/// The standard layout's hints for a game with `buttons` buttons (`0..=6`): the stick or the
/// D-pad moves, and A, B, X, Y, L1 and R1 are buttons 1 to 6.
#[must_use]
pub fn standard_hints(buttons: u8) -> Vec<ControlHint> {
    const PADS: [&str; 7] =
        ["", "A", "A, B", "A, B, X", "A, B, X, Y", "A, B, X, Y, L1", "A, B, X, Y, L1, R1"];
    const DOES: [&str; 7] = [
        "",
        "button 1",
        "buttons 1, 2",
        "buttons 1 to 3",
        "buttons 1 to 4",
        "buttons 1 to 5",
        "buttons 1 to 6",
    ];
    let n = usize::from(buttons.min(6));
    let mut out = vec![("Left stick, D-pad", "move")];
    if n > 0 {
        out.push((PADS[n], DOES[n]));
    }
    out
}

/// Borrowed native unrotated RGBA8888 frame produced by an [`ArcadeDriver`].
#[derive(Clone, Copy, Debug)]
pub struct VideoFrame<'a> {
    /// Native width in pixels.
    pub width: u32,
    /// Native height in pixels.
    pub height: u32,
    /// Packed RGBA8888 pixels (`width * height * 4` bytes).
    pub rgba: &'a [u8],
}

/// Common interface implemented by every 2D arcade hardware family driver.
pub trait ArcadeDriver: Send {
    /// Static ROM set descriptor for the loaded board.
    fn rom_set(&self) -> &'static RomSetDesc;

    /// Concise hardware description shown in the menu and dev tools.
    fn hardware_summary(&self) -> String;

    /// Advances the emulated arcade board by one video frame.
    fn step_frame(&mut self, input: &FrameInput, render_video: bool, render_audio: bool);

    /// Resets the emulated board to power-on state while preserving NVRAM.
    fn reset(&mut self);

    /// Returns the most recently rendered native (unrotated) RGBA8888 framebuffer.
    fn video_frame(&self) -> VideoFrame<'_>;

    /// Native audio sample rate in Hz (default `44_100`).
    fn audio_sample_rate(&self) -> u32 {
        cab_sched::DEFAULT_SAMPLE_RATE
    }

    /// Interleaved stereo `i16` PCM audio samples generated during the last frame.
    fn audio_samples(&self) -> &[i16];

    /// Applies live-changeable hardware configuration (Free Play, DIPs, CPU speed).
    fn apply_config(&mut self, _config: &DriverConfig) {}

    /// Number of deterministic warmup frames to skip power-on RAM tests when Fast Boot is enabled.
    fn fast_boot_frames(&self) -> usize {
        0
    }

    /// Serializes or restores complete board state through `forge-state`.
    fn state(&mut self, io: &mut StateIo);

    /// Optional battery-backed NVRAM / EEPROM slice for `.sav` persistence.
    fn nvram(&self) -> Option<&[u8]> {
        None
    }

    /// Restores persisted NVRAM / EEPROM bytes at boot.
    fn load_nvram(&mut self, _data: &[u8]) {}

    /// Optional high-score RAM snapshot for classic boards without physical NVRAM.
    fn hiscore_snapshot(&self) -> Option<Vec<u8>> {
        None
    }

    /// Restores a previously saved high-score RAM snapshot.
    fn load_hiscore(&mut self, _data: &[u8]) {}

    /// Optional primary work RAM exposed for memory inspection and dev hashing.
    fn system_ram(&mut self) -> Option<&mut [u8]> {
        None
    }

    /// Optional primary work RAM of a 16-bit board, a word per even address, when it is not
    /// kept as bytes.
    fn system_ram_words(&self) -> Option<&[u16]> {
        None
    }

    /// How many light guns the loaded set has (`0` for none). `cabemu-core` aims them and
    /// draws their sights only when this is above zero.
    fn light_guns(&self) -> usize {
        0
    }

    /// Whether the game draws each gun's sight itself while it plays: `cabemu-core` then draws none.
    fn game_draws_sights(&self) -> bool {
        false
    }

    /// Whether player `player`'s gun aims with the right stick only (the left one has another
    /// job on the board, such as steering).
    fn gun_right_stick_only(&self, _player: usize) -> bool {
        false
    }

    /// How many monitors the picture shows, side by side and one above another. Each is a 4:3 tube in
    /// the set's orientation.
    fn monitors(&self) -> (u32, u32) {
        (1, 1)
    }

    /// Whether the left stick is the cabinet's joystick, like the D-pad. A set with `uses_analog` gets
    /// its sticks only as `FrameInput::axes`, so a board that reads such a set's joystick from the
    /// pad says so here, and `cabemu-core` presses the directions of the stick too.
    fn left_stick_is_pad(&self) -> bool {
        false
    }

    /// How the loaded game is played on a gamepad, for the menu: each control and what it does
    /// in this game. Empty (the default) leaves it to `cabemu-core`: the gun layout on a board
    /// with guns, or else [`standard_hints`]. Driving boards give [`drive::hints`].
    fn control_hints(&self) -> Vec<ControlHint> {
        Vec::new()
    }

    /// Optional BIOS / MCU firmware override for `--features firmware` boundary watching.
    fn set_firmware_override(&mut self, _bytes: Vec<u8>) {}
}

#[cfg(test)]
mod stick_tests {
    use super::{ArcadePad, FrameInput};

    #[test]
    fn the_left_stick_presses_the_directions_it_points_to() {
        let at = |x, y| {
            let mut input = FrameInput::default();
            input.axes[1] = [x, y, 0, 0];
            input.left_stick_as_pad(1).0
        };
        assert_eq!(at(0, 0), 0);
        assert_eq!(at(9_000, 9_000), 0, "not pushed far enough");
        assert_eq!(at(-32_767, 4_000), ArcadePad::LEFT);
        assert_eq!(at(2_000, 32_767), ArcadePad::UP);
        assert_eq!(at(23_000, -23_000), ArcadePad::RIGHT | ArcadePad::DOWN);
    }

    #[test]
    fn a_dial_turns_in_proportion_to_the_stick() {
        let mut input = FrameInput::default();
        input.axes[0] = [32_767, -16_384, 1_000, 0];
        assert_eq!([0, 1, 2].map(|a| input.axis_turn(0, a, 10)), [10, -5, 0]);
    }
}
