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

const CLIP_THRESHOLD: u16 = 32760;
const IDLE_CUTOFF_FRAME: u64 = 180;

struct LabMachine {
    console: ArcadeConsole,
    audio_peak: u16,
    audio_nonzero_samples: u64,
    audio_total_samples: u64,
    audio_dc_sum: f64,
    audio_clip_samples: u64,
    audio_left_sum: f64,
    audio_right_sum: f64,
    audio_left_sq_sum: f64,
    audio_right_sq_sum: f64,
    audio_stereo_frames: u64,
    audio_idle_sum: f64,
    audio_idle_sq_sum: f64,
    audio_idle_samples: u64,
    audio_ingame_sum: f64,
    audio_ingame_sq_sum: f64,
    audio_ingame_samples: u64,
}

impl LabMachine {
    fn new(console: ArcadeConsole) -> Self {
        Self {
            console,
            audio_peak: 0,
            audio_nonzero_samples: 0,
            audio_total_samples: 0,
            audio_dc_sum: 0.0,
            audio_clip_samples: 0,
            audio_left_sum: 0.0,
            audio_right_sum: 0.0,
            audio_left_sq_sum: 0.0,
            audio_right_sq_sum: 0.0,
            audio_stereo_frames: 0,
            audio_idle_sum: 0.0,
            audio_idle_sq_sum: 0.0,
            audio_idle_samples: 0,
            audio_ingame_sum: 0.0,
            audio_ingame_sq_sum: 0.0,
            audio_ingame_samples: 0,
        }
    }

    fn record_audio(&mut self, frame: u64, samples: &[i16]) {
        let is_idle = frame < IDLE_CUTOFF_FRAME;
        for &s in samples {
            let amp = s.unsigned_abs();
            if amp > self.audio_peak {
                self.audio_peak = amp;
            }
            if amp >= CLIP_THRESHOLD {
                self.audio_clip_samples += 1;
            }
            if s != 0 {
                self.audio_nonzero_samples += 1;
            }
            let v = f64::from(i32::from(s));
            self.audio_dc_sum += v;
            if is_idle {
                self.audio_idle_sum += v;
                self.audio_idle_sq_sum += v * v;
            } else {
                self.audio_ingame_sum += v;
                self.audio_ingame_sq_sum += v * v;
            }
        }
        for pair in samples.as_chunks::<2>().0 {
            let l = f64::from(i32::from(pair[0]));
            let r = f64::from(i32::from(pair[1]));
            self.audio_left_sum += l;
            self.audio_right_sum += r;
            self.audio_left_sq_sum += l * l;
            self.audio_right_sq_sum += r * r;
            self.audio_stereo_frames += 1;
        }
        let n = samples.len() as u64;
        self.audio_total_samples += n;
        if is_idle {
            self.audio_idle_samples += n;
        } else {
            self.audio_ingame_samples += n;
        }
    }

    fn ac_rms(sum: f64, sq_sum: f64, count: u64) -> f64 {
        if count == 0 {
            return 0.0;
        }
        let n = count as f64;
        let mean = sum / n;
        ((sq_sum / n) - mean * mean).max(0.0).sqrt()
    }

    fn audio_dc(&self) -> f64 {
        if self.audio_total_samples > 0 {
            self.audio_dc_sum / self.audio_total_samples as f64
        } else {
            0.0
        }
    }

    fn audio_clip_ratio(&self) -> f64 {
        if self.audio_total_samples > 0 {
            self.audio_clip_samples as f64 / self.audio_total_samples as f64
        } else {
            0.0
        }
    }

    fn audio_idle_rms(&self) -> f64 {
        Self::ac_rms(self.audio_idle_sum, self.audio_idle_sq_sum, self.audio_idle_samples)
    }

    fn audio_ingame_rms(&self) -> f64 {
        Self::ac_rms(self.audio_ingame_sum, self.audio_ingame_sq_sum, self.audio_ingame_samples)
    }

    fn audio_lr_ratio(&self) -> f64 {
        if self.audio_stereo_frames == 0 {
            return 1.0;
        }
        let l_ac =
            Self::ac_rms(self.audio_left_sum, self.audio_left_sq_sum, self.audio_stereo_frames);
        let r_ac =
            Self::ac_rms(self.audio_right_sum, self.audio_right_sq_sum, self.audio_stereo_frames);
        let hi = l_ac.max(r_ac);
        if hi < 1e-6 { 1.0 } else { l_ac.min(r_ac) / hi }
    }

    fn audio_flags(&self, audio_silent: bool) -> Vec<&'static str> {
        let mut flags = Vec::new();
        let dc = self.audio_dc().abs();
        let clip = self.audio_clip_ratio();
        let idle_rms = self.audio_idle_rms();
        let ingame_rms = self.audio_ingame_rms();
        let lr = self.audio_lr_ratio();

        if audio_silent {
            flags.push("silent");
        }
        if dc > 2000.0 {
            flags.push("high_dc");
        }
        if clip > 0.01 {
            flags.push("clipping");
        }
        if idle_rms > 500.0 && ingame_rms <= idle_rms * 1.15 {
            flags.push("stuck_idle_noise");
        }
        if (idle_rms >= 50.0 || ingame_rms >= 50.0) && lr < 0.05 {
            flags.push("dead_channel");
        }
        flags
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
        let samples = self.console.audio_samples().to_vec();
        self.record_audio(frame, &samples);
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
        let round1 = |v: f64| (v * 10.0).round() / 10.0;
        let round4 = |v: f64| (v * 10_000.0).round() / 10_000.0;
        let nonzero_pct = if self.audio_total_samples > 0 {
            round1((self.audio_nonzero_samples as f64 * 100.0) / self.audio_total_samples as f64)
        } else {
            0.0
        };
        let audio_silent = self.console.frame_count() >= 300 && self.audio_peak == 0;
        let audio_dc = round1(self.audio_dc());
        let audio_clip_ratio = round4(self.audio_clip_ratio());
        let audio_idle_rms = round1(self.audio_idle_rms());
        let audio_ingame_rms = round1(self.audio_ingame_rms());
        let audio_lr_ratio = round4(self.audio_lr_ratio());
        let audio_flags = self.audio_flags(audio_silent);
        let look = audio_silent || !audio_flags.is_empty();
        let what = json!({
            "shortname": desc.shortname,
            "parent": desc.canonical_parent(),
            "driver": desc.driver_id,
            "hardware": self.console.hardware_summary(),
            "audio_peak": self.audio_peak,
            "audio_nonzero_pct": nonzero_pct,
            "audio_silent": audio_silent,
            "audio_dc": audio_dc,
            "audio_clip_ratio": audio_clip_ratio,
            "audio_idle_rms": audio_idle_rms,
            "audio_ingame_rms": audio_ingame_rms,
            "audio_lr_ratio": audio_lr_ratio,
            "audio_flags": audio_flags,
        });
        Some(Notes { look, what })
    }
}

fn main() -> ExitCode {
    if cabemu_core::DYN_BUS {
        eprintln!(
            "cabemu-lab: built with the development switch dyn-bus; its results are not kept"
        );
        return ExitCode::FAILURE;
    }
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
    fn games_list_leaves_out_the_not_listed_sets() {
        let listed: std::collections::HashSet<&str> = LAB
            .games
            .lines()
            .filter(|line| !line.starts_with('#'))
            .filter_map(|line| line.split('\t').nth(1))
            .collect();
        let not_listed = include_str!("../not-listed.tsv")
            .lines()
            .filter(|line| !line.starts_with('#') && !line.is_empty())
            .filter_map(|line| line.split('\t').next());
        for set in not_listed {
            assert!(
                !listed.contains(set),
                "{set} is in not-listed.tsv and must not be in games.tsv"
            );
        }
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
        assert_eq!(notes.what["audio_flags"], json!([]));
        assert_eq!(notes.what["audio_idle_rms"], json!(0.0));
        assert!(notes.what["audio_ingame_rms"].as_f64().unwrap_or(0.0) > 0.0);
        assert_eq!(notes.what["audio_lr_ratio"], json!(1.0));
    }

    #[test]
    fn lab_machine_audio_telemetry_flags_dc_clipping_and_dead_channel() {
        let zip =
            build_stored_zip(&[("test.rom", b"CABEMU_TEST_ROM_V1\0\0\0\0\0\0\0\0\0\0\0\0\0\0")]);
        let settings =
            CoreSettings { save_nvram: false, fast_boot: true, ..CoreSettings::default() };
        let console =
            ArcadeConsole::load(&zip, Some("cabtest.zip"), &EmptyRomSource, settings).unwrap();
        let mut machine = LabMachine::new(console);
        // Feed biased clipped left-only audio in idle and ingame phases.
        let mut buf = Vec::with_capacity(200);
        for i in 0..100usize {
            buf.push(if i % 4 < 2 { 32765i16 } else { -20000i16 });
            buf.push(0);
        }
        machine.record_audio(10, &buf);
        machine.record_audio(200, &buf);
        let flags = machine.audio_flags(false);
        assert!(flags.contains(&"high_dc"), "expected high_dc in {flags:?}");
        assert!(flags.contains(&"clipping"), "expected clipping in {flags:?}");
        assert!(flags.contains(&"dead_channel"), "expected dead_channel in {flags:?}");
        assert!(machine.audio_lr_ratio() < 0.05);
    }
}
