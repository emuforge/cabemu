//! The cabemu compatibility lab: `forge-sweep` runner for 2D arcade ROM sets.
#![forbid(unsafe_code)]

use std::path::Path;
use std::process::ExitCode;

use cabemu_core::{Console as ArcadeConsole, CoreSettings, RawInput};
use forge_sweep::serde_json::json;
use forge_sweep::{Buttons, Lab, Machine, NotStarted, Notes, Picture};

/// Raw P1 input bit positions matching `cabemu-core` / `ArcadePad`.
const BIT_UP: u32 = 1 << 0;
const BIT_DOWN: u32 = 1 << 1;
const BIT_LEFT: u32 = 1 << 2;
const BIT_RIGHT: u32 = 1 << 3;
const BIT_BTN1: u32 = 1 << 4;
const BIT_BTN2: u32 = 1 << 5;
const BIT_BTN3: u32 = 1 << 6;
const BIT_START: u32 = 1 << 10;
const BIT_COIN: u32 = 1 << 11;

static LAB: Lab = Lab {
    emulator: "cabemu",
    system: "arcade",
    commit: env!("LAB_COMMIT"),
    games: include_str!("../games.tsv"),
    kinds: &["zip"],
    identify,
    start,
};

fn identify(path: &Path) -> Result<String, String> {
    let (_desc, info) = cabemu_core::identify_file(path)?;
    Ok(info.id)
}

fn start(path: &Path) -> Result<Box<dyn Machine>, NotStarted> {
    // Enable deterministic fast_boot in the headless lab so boards with long
    // authentic power-on RAM/ROM self-tests (13s-48s, e.g. bgaregga, batrider,
    // mappy, rallyx, pow) finish POST before the 15s sweep window while
    // keeping CoreSettings::default().fast_boot == false for normal play.
    let settings = CoreSettings { save_nvram: false, fast_boot: true, ..CoreSettings::default() };
    let console = ArcadeConsole::load_file(path, settings).map_err(NotStarted::Game)?;
    Ok(Box::new(LabMachine::new(console)))
}

struct LabMachine {
    console: ArcadeConsole,
    audio_peak: u16,
    audio_nonzero_samples: u64,
    audio_total_samples: u64,
}

impl LabMachine {
    fn new(console: ArcadeConsole) -> Self {
        Self { console, audio_peak: 0, audio_nonzero_samples: 0, audio_total_samples: 0 }
    }
}

fn buttons_to_bits(buttons: Buttons) -> u32 {
    let Buttons { start, yes, no, right, left, up, down } = buttons;
    let mut bits = 0u32;
    if up {
        bits |= BIT_UP;
    }
    if down {
        bits |= BIT_DOWN;
    }
    if left {
        bits |= BIT_LEFT;
    }
    if right {
        bits |= BIT_RIGHT;
    }
    if yes {
        bits |= BIT_BTN1;
    }
    if no {
        bits |= BIT_BTN2;
    }
    if start {
        bits |= BIT_START;
    }
    bits
}

/// Deterministic arcade coin-up, start, and confirm pulses driven purely from the
/// console's frame counter (which is serialized in savestates, keeping `steady`
/// and control measurement 100% reproducible).
///
/// Pulses are spaced with clean release gaps so coin-debounce and credit latches
/// register reliably, and placed strictly outside `forge-sweep`'s 60-frame
/// `[300*k, 300*k + 60)` control-measurement windows.
fn arcade_coin_start_bits(frame: u64) -> u32 {
    match frame {
        // Cycle 1 (3.0s - 4.7s): fast-booting cabinets.
        180..188 | 212..220 => BIT_COIN,
        244..252 => BIT_START,
        272..280 => BIT_BTN1,
        // Cycle 2 (6.3s - 8.6s): cabinets with longer POST/MCU init.
        380..388 | 412..420 => BIT_COIN,
        444..452 => BIT_START,
        476..484 => BIT_BTN1,
        508..516 => BIT_BTN2,
        // Cycle 3 (11.3s - 13.6s): multi-stage select screens or extra-long POST.
        680..688 | 712..720 => BIT_COIN,
        744..752 => BIT_START,
        776..784 => BIT_BTN1,
        808..816 => BIT_BTN3,
        _ => 0,
    }
}

impl Machine for LabMachine {
    fn rate(&self) -> f64 {
        self.console.frame_rate()
    }

    fn run_frame(&mut self, buttons: Buttons) -> Result<(), String> {
        let frame = self.console.frame_count();
        let p1 = buttons_to_bits(buttons) | arcade_coin_start_bits(frame);
        let raw = RawInput { buttons: [p1, 0, 0, 0], axes: [[0; 4]; 4] };
        self.console.step_frame_opts(&raw, true, true);
        let samples = self.console.audio_samples();
        for &s in samples {
            let amp = s.unsigned_abs();
            if amp > self.audio_peak {
                self.audio_peak = amp;
            }
            if s != 0 {
                self.audio_nonzero_samples += 1;
            }
        }
        self.audio_total_samples += samples.len() as u64;
        Ok(())
    }

    fn picture(&self) -> Picture {
        let (width, height, rgb) = self.console.picture_rgb();
        Picture { width: width as usize, height: height as usize, rgb }
    }

    fn save_state(&mut self) -> Vec<u8> {
        self.console.save_state()
    }

    fn load_state(&mut self, state: &[u8]) -> Result<(), String> {
        self.console.load_state(state)
    }

    fn audio_peak(&self) -> Option<u16> {
        Some(self.audio_peak)
    }

    fn notes(&self) -> Option<Notes> {
        let desc = self.console.rom_set();
        let nonzero_pct = if self.audio_total_samples > 0 {
            let raw = (self.audio_nonzero_samples as f64 * 100.0) / self.audio_total_samples as f64;
            (raw * 10.0).round() / 10.0
        } else {
            0.0
        };
        let audio_silent = self.console.frame_count() >= 300 && self.audio_peak == 0;
        let what = json!({
            "shortname": desc.shortname,
            "parent": desc.canonical_parent(),
            "driver": desc.driver_id,
            "hardware": self.console.hardware_summary(),
            "audio_peak": self.audio_peak,
            "audio_nonzero_pct": nonzero_pct,
            "audio_silent": audio_silent,
        });
        Some(Notes { look: audio_silent, what })
    }
}

fn main() -> ExitCode {
    forge_sweep::main(&LAB)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cabemu_core::{EmptyRomSource, build_stored_zip};

    #[test]
    fn games_list_is_valid() {
        forge_sweep::games::check(LAB.games).unwrap();
    }

    #[test]
    fn each_lab_button_maps_to_a_distinct_bit() {
        let press = |f: fn(&mut Buttons)| {
            let mut b = Buttons::default();
            f(&mut b);
            buttons_to_bits(b)
        };
        let all = [
            press(|b| b.start = true),
            press(|b| b.yes = true),
            press(|b| b.no = true),
            press(|b| b.up = true),
            press(|b| b.down = true),
            press(|b| b.left = true),
            press(|b| b.right = true),
        ];
        let mut mask = 0u32;
        for bits in all {
            assert_eq!(bits.count_ones(), 1);
            assert_eq!(mask & bits, 0);
            mask |= bits;
        }
        assert_eq!(mask.count_ones(), 7);
    }

    #[test]
    fn arcade_coin_start_pulses_are_separated_and_avoid_measure_windows() {
        let mut seen = 0u32;
        for frame in 0..1200u64 {
            let bits = arcade_coin_start_bits(frame);
            seen |= bits;
            // Coin and Start never overlap on the same frame.
            assert_eq!(bits & (BIT_COIN | BIT_START), bits & (BIT_COIN | BIT_START));
            assert!(!((bits & BIT_COIN) != 0 && (bits & BIT_START) != 0));
            // Nothing injected inside [300*k, 300*k + 60) measurement windows (k >= 1).
            if frame >= 300 && (frame % 300) < 60 {
                assert_eq!(bits, 0, "frame {frame} overlaps forge-sweep measure window");
            }
        }
        for required in [BIT_COIN, BIT_START, BIT_BTN1, BIT_BTN2, BIT_BTN3] {
            assert_ne!(seen & required, 0, "missing bit {required:#x}");
        }
    }

    #[test]
    fn lab_machine_coins_up_renders_audio_and_stays_steady() {
        let zip =
            build_stored_zip(&[("test.rom", b"CABEMU_TEST_ROM_V1\0\0\0\0\0\0\0\0\0\0\0\0\0\0")]);
        let start_fn = move || -> Result<Box<dyn Machine>, String> {
            let settings =
                CoreSettings { save_nvram: false, fast_boot: true, ..CoreSettings::default() };
            let console =
                ArcadeConsole::load(&zip, Some("cabtest.zip"), &EmptyRomSource, settings)?;
            Ok(Box::new(LabMachine::new(console)))
        };

        let steady = forge_sweep::steady(&start_fn, 6).unwrap();
        assert!(steady.is_steady(), "lab machine should be deterministic: {steady}");

        let mut machine = start_fn().unwrap();
        assert_eq!(machine.audio_peak(), Some(0));
        for _ in 0..300 {
            machine.run_frame(Buttons::default()).unwrap();
        }
        // TestBoard emits tone on BTN1, which arcade_coin_start_bits pulses at frames 272..280.
        assert!(
            machine.audio_peak().is_some_and(|p| p > 0),
            "expected non-zero audio after coin/start/action cycle"
        );
        let notes = machine.notes().unwrap();
        assert!(!notes.look);
        assert_eq!(notes.what["audio_silent"], json!(false));
    }
}
