//! Core settings data types shared between `cabemu-core`, `apps/cabemu`, and `apps/cabemu-dev`.

use cab_drivers::drive::DriveTuning;
use cab_drivers::{CpuMode, Difficulty, DriverConfig, Region};
use cab_sched::RotationMode;
use forge_extra_autofire::TurboRate;
use forge_extra_speed::PercentOverclock;
use forge_state::{StateIo, Stateful};

/// CPU speed choices exposed in `cabemu`'s flat settings menu (backed by `forge-extra-speed`).
pub const CPU_SPEED_CHOICES: [&str; 4] = ["100% (Stock)", "125%", "150%", "200%"];

/// How the player triggers the arcade cabinet's Service / Test menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ServiceInputMode {
    /// Dedicated Service button on the controller or keyboard (default).
    #[default]
    ServiceButton,
    /// Hold Player 1 Start for 3 seconds (180 frames).
    HoldStart,
    /// Press Player 1 Coin + Start simultaneously.
    CoinPlusStart,
    /// Disabled (ignores service input).
    Off,
}

impl ServiceInputMode {
    /// Menu choices matching [`Self::from_index`] and [`Self::to_index`].
    pub const CHOICES: [&str; 4] = ["Service Button", "Hold Start", "Coin + Start", "Off"];

    /// Converts a menu index into a [`ServiceInputMode`] (unknown values default to [`Self::ServiceButton`]).
    #[inline]
    #[must_use]
    pub const fn from_index(index: usize) -> Self {
        match index {
            1 => Self::HoldStart,
            2 => Self::CoinPlusStart,
            3 => Self::Off,
            _ => Self::ServiceButton,
        }
    }

    /// Returns the menu index (`0..=3`).
    #[inline]
    #[must_use]
    pub const fn to_index(self) -> usize {
        match self {
            Self::ServiceButton => 0,
            Self::HoldStart => 1,
            Self::CoinPlusStart => 2,
            Self::Off => 3,
        }
    }
}

impl Stateful for ServiceInputMode {
    fn state(&mut self, io: &mut StateIo) {
        let mut idx = self.to_index() as u8;
        idx.state(io);
        if io.loading() {
            *self = Self::from_index(usize::from(idx));
        }
    }
}

/// Maps cabemu's 4-choice CPU Speed menu index (`0..=3`) to [`PercentOverclock`].
#[inline]
#[must_use]
pub const fn cpu_speed_from_index(index: usize) -> PercentOverclock {
    match index {
        1 => PercentOverclock::Pct125,
        2 => PercentOverclock::Pct150,
        3 => PercentOverclock::Pct200,
        _ => PercentOverclock::Stock100,
    }
}

/// Complete flat configuration for [`crate::Console`].
///
/// Every optional enhancement defaults to hardware-accurate zero-cost behavior.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoreSettings {
    /// Screen rotation / vertical TATE mode.
    pub rotation: RotationMode,
    /// How cabinet Service / Test mode is triggered.
    pub service_input: ServiceInputMode,
    /// Hardware jumper / BIOS region selection.
    pub region: Region,
    /// Free Play DIP / Soft-DIP override.
    pub free_play: bool,
    /// Difficulty DIP / Soft-DIP preference.
    pub difficulty: Difficulty,
    /// Generic hardware DIP switch bank A (`0..=255`).
    pub dip_a: u8,
    /// Generic hardware DIP switch bank B (`0..=255`).
    pub dip_b: u8,
    /// Persist hardware NVRAM / EEPROM to `.sav` files (default `true`).
    pub save_nvram: bool,
    /// Pointer, trackball, spinner, and analog stick sensitivity (`25..=300`, default `100`).
    pub analog_sensitivity_pct: u16,
    /// Main CPU overclock via `forge-extra-speed` (`Stock100` by default, zero-cost when stock).
    pub cpu_speed: PercentOverclock,
    /// Arcade multi-button combo macros via `forge-extra-autofire` (default `false`, zero-cost when off).
    pub button_macros: bool,
    /// Frame-counted rapid-fire via `forge-extra-autofire` (`Off` by default, zero-cost when off).
    pub autofire_rate: TurboRate,
    /// Warm arcade cabinet low-pass audio filter (default `false`, zero-cost when off).
    pub arcade_lowpass: bool,
    /// Persist RAM high-score tables for non-NVRAM boards (default `false`, zero-cost when off).
    pub save_hiscores: bool,
    /// Deterministic fast-boot skip of power-on self-test (default `false`, zero-cost when off).
    pub fast_boot: bool,
    /// Draw each light gun's sight over the picture (default `true`; boards without guns draw
    /// nothing). A display choice: not kept in savestates.
    pub crosshair: bool,
    /// Whether the right stick shoots in games that shoot the way the player walks (Out Zone).
    pub right_stick_shoots: bool,
    /// Light-gun stick dead zone, percent of travel read as centred (`0..=20`, default `6`).
    /// Kept in savestates with the aims (`CORE` version 3), as it changes what the game reads.
    pub gun_dead_zone_pct: u8,
    /// Light-gun stick edge band, percent of outer travel read as the edge (`0..=15`, default `4`).
    pub gun_edge_pct: u8,
    /// Steering dead zone, percent of stick travel read as straight ahead (`0..=20`, default
    /// `3`). Kept in savestates (`CORE` version 4), as it changes what the game reads.
    pub steer_dead_zone_pct: u8,
    /// Steering range, percent of stick travel that reaches full lock (`50..=100`, default
    /// `100`).
    pub steer_range_pct: u8,
    /// Pedal dead zone, percent of trigger travel read as released (`0..=20`, default `4`).
    pub pedal_dead_zone_pct: u8,
    /// Which path runs the main processor: a developer option, not kept in savestates.
    pub cpu: CpuMode,
}

impl Default for CoreSettings {
    fn default() -> Self {
        Self {
            rotation: RotationMode::Auto,
            service_input: ServiceInputMode::ServiceButton,
            region: Region::Auto,
            free_play: false,
            difficulty: Difficulty::Default,
            dip_a: 0,
            dip_b: 0,
            save_nvram: true,
            analog_sensitivity_pct: 100,
            cpu_speed: PercentOverclock::Stock100,
            button_macros: false,
            autofire_rate: TurboRate::Off,
            arcade_lowpass: false,
            save_hiscores: false,
            fast_boot: false,
            crosshair: true,
            right_stick_shoots: true,
            gun_dead_zone_pct: 6,
            gun_edge_pct: 4,
            steer_dead_zone_pct: 3,
            steer_range_pct: 100,
            pedal_dead_zone_pct: 4,
            cpu: CpuMode::Fast,
        }
    }
}

impl CoreSettings {
    /// How sticks and triggers become steering and pedals, for the driving boards.
    #[must_use]
    pub const fn drive_tuning(&self) -> DriveTuning {
        DriveTuning {
            steer_dead_zone_pct: self.steer_dead_zone_pct,
            steer_range_pct: self.steer_range_pct,
            pedal_dead_zone_pct: self.pedal_dead_zone_pct,
        }
    }

    /// Converts core settings into the [`DriverConfig`] consumed by board drivers.
    #[must_use]
    pub const fn driver_config(&self) -> DriverConfig {
        DriverConfig {
            region: self.region,
            free_play: self.free_play,
            difficulty: self.difficulty,
            dip_a: self.dip_a,
            dip_b: self.dip_b,
            cpu_speed_percent: self.cpu_speed.percent(),
            fast_boot: self.fast_boot,
            analog_sensitivity_pct: self.analog_sensitivity_pct,
            cpu: self.cpu,
        }
    }
}

impl Stateful for CoreSettings {
    fn state(&mut self, io: &mut StateIo) {
        self.rotation.state(io);
        self.service_input.state(io);
        self.region.state(io);
        self.free_play.state(io);
        self.difficulty.state(io);
        self.dip_a.state(io);
        self.dip_b.state(io);
        self.save_nvram.state(io);
        self.analog_sensitivity_pct.state(io);
        let mut speed_idx = self.cpu_speed.to_index() as u8;
        speed_idx.state(io);
        if io.loading() {
            self.cpu_speed = PercentOverclock::from_index(usize::from(speed_idx));
        }
        self.button_macros.state(io);
        let mut turbo_idx = self.autofire_rate.to_index() as u8;
        turbo_idx.state(io);
        if io.loading() {
            self.autofire_rate = TurboRate::from_index(usize::from(turbo_idx));
        }
        self.arcade_lowpass.state(io);
        self.save_hiscores.state(io);
        self.fast_boot.state(io);
    }
}
