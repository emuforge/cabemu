//! Fast standalone `cabemu` input smoke test (no MAME required).
//!
//! Boots a ROM set past POST (`fast_boot: true`, with the NVRAM a first boot wrote), waits
//! while coin + start is still ignored during the board's power-on tests, snapshots the settled title
//! screen, verifies that `coin` + `start` transitions the game away from idle
//! attract mode, and then branches from the in-play snapshot to verify each
//! direction (`up`, `down`, `left`, `right`) and fire/action button (`btn1`
//! single-tap, sustained hold, double-tap, plus `btn2` and `btn3`).
//!
//! Comparing a 2-frame `btn1` tap against a 30-frame `btn1` hold and a double
//! tap catches edge-vs-held bit swaps (such as the Namco 51xx fire-bit bug)
//! as well as dead or stuck inputs, even on boards whose MAME reference run
//! cannot execute due to missing device ROMs.

use std::path::Path;

use cabemu_core::{Console, CoreSettings, RawInput, RotationMode};
use serde_json::{Value, json};

const BIT_UP: u32 = 1 << 0;
const BIT_DOWN: u32 = 1 << 1;
const BIT_LEFT: u32 = 1 << 2;
const BIT_RIGHT: u32 = 1 << 3;
const BIT_BTN1: u32 = 1 << 4;
const BIT_BTN2: u32 = 1 << 5;
const BIT_BTN3: u32 = 1 << 6;
const BIT_START: u32 = 1 << 10;
const BIT_COIN: u32 = 1 << 11;

/// Idle frames after `fast_boot` before snapping the title/attract baseline.
const TITLE_SETTLE_FRAMES: usize = 120;
/// Frames added, with one Start press, before coin + start is tried again on a board that has
/// not reacted: one still in its power-on tests ignores the coin, so the probe follows its boot
/// rather than reading that as dead inputs.
const BOOT_STEP_FRAMES: usize = 300;
/// Most idle frames waited for the boot after [`TITLE_SETTLE_FRAMES`] (40 s at 60 Hz).
const BOOT_WAIT_LIMIT: usize = 2400;
/// First post-start probe window (6s): catches fast-starting games before an
/// idle player can die to early hazards.
const COIN_START_WINDOW1: usize = 360;
/// Second post-start probe window (+360 frames): catches games with longer
/// boot/title transitions, stage-ready, or character-select/VS intros.
const COIN_START_WINDOW2_DELTA: usize = 360;
/// Frames per in-play directional / button probe branch.
const PROBE_FRAMES: usize = 36;

/// FNV-1a 64-bit digest for fast, allocation-free RAM and framebuffer checks.
fn fnv64(bytes: &[u8]) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in bytes {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn non_black_pixels(rgba: &[u8]) -> usize {
    rgba.as_chunks::<4>().0.iter().filter(|px| (px[0] | px[1] | px[2]) != 0).count()
}

fn peak_audio(samples: &[i16]) -> u16 {
    samples.iter().map(|&s| s.unsigned_abs()).max().unwrap_or(0)
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ProbeDigest {
    fb_hash: u64,
    ram_hash: u64,
    non_black: usize,
    audio_peak: u16,
}

fn digest_console(console: &mut Console, audio_peak: u16) -> ProbeDigest {
    let (_, _, rgba) = console.video_output();
    let fb_hash = fnv64(rgba);
    let non_black = non_black_pixels(rgba);
    let ram_hash = console.work_ram().map_or(0, |r| fnv64(&r));
    ProbeDigest { fb_hash, ram_hash, non_black, audio_peak }
}

impl ProbeDigest {
    fn differs_from(self, other: Self) -> bool {
        self.fb_hash != other.fb_hash || self.ram_hash != other.ram_hash
    }
}

/// Steps `console` for `frames` using `input_fn(frame)`, tracking peak audio
/// and rendering video on the final frame.
fn step_branch(
    console: &mut Console,
    frames: usize,
    mut input_fn: impl FnMut(usize) -> u32,
) -> ProbeDigest {
    let mut peak = 0u16;
    for f in 0..frames {
        let bits = input_fn(f);
        let input = RawInput { buttons: [bits, 0, 0, 0], axes: [[0; 4]; 4] };
        let render_video = f + 1 == frames;
        console.step_frame_opts(&input, render_video, true);
        peak = peak.max(peak_audio(console.audio_samples()));
    }
    digest_console(console, peak)
}

/// Coin + start + select-confirm over [`COIN_START_WINDOW1`], 30 frames apart as in the
/// comparison runs' schedule (`schedule::build`): boards that poll the coin slowly (Exidy 440)
/// miss a second coin or a start that comes 16 frames after the first.
fn coin_start_bits(frame: usize) -> u32 {
    match frame {
        0..8 | 30..38 => BIT_COIN,
        60..68 | 150..158 => BIT_START,
        90..98 | 190..198 | 230..238 => BIT_BTN1,
        _ => 0,
    }
}

#[derive(Default)]
struct ControlProbe {
    savestate_ok: bool,
    dirs: Vec<&'static str>,
    btn1_reacted: bool,
    btn1_hold_differs: bool,
    btn1_double_tap_differs: bool,
    btn2_reacted: bool,
    btn3_reacted: bool,
}

impl ControlProbe {
    fn score(&self) -> usize {
        self.dirs.len()
            + usize::from(self.btn1_reacted) * 4
            + usize::from(self.btn1_double_tap_differs)
            + usize::from(self.btn2_reacted) * 2
            + usize::from(self.btn3_reacted) * 2
    }

    fn any(&self) -> bool {
        !self.dirs.is_empty() || self.btn1_reacted || self.btn2_reacted || self.btn3_reacted
    }
}

/// Runs directional and button probes from `play_state` (each branching cleanly
/// for [`PROBE_FRAMES`] frames).
fn probe_controls(console: &mut Console, play_state: &[u8]) -> ControlProbe {
    let mut out = ControlProbe { savestate_ok: true, ..ControlProbe::default() };
    if console.load_state(play_state).is_err() {
        out.savestate_ok = false;
        return out;
    }
    let base = step_branch(console, PROBE_FRAMES, |_| 0);

    for (name, bit) in
        [("up", BIT_UP), ("down", BIT_DOWN), ("left", BIT_LEFT), ("right", BIT_RIGHT)]
    {
        if console.load_state(play_state).is_ok() {
            let d = step_branch(console, PROBE_FRAMES, |f| if f < 24 { bit } else { 0 });
            if d.differs_from(base) {
                out.dirs.push(name);
            }
        }
    }

    let mut tap1 = None;
    if console.load_state(play_state).is_ok() {
        // 3-frame press ensures 30 Hz and 60 Hz polling loops both catch the press
        // while staying short enough to separate single-tap from a 30-frame hold.
        let d = step_branch(console, PROBE_FRAMES, |f| if f < 3 { BIT_BTN1 } else { 0 });
        out.btn1_reacted = d.differs_from(base);
        tap1 = Some(d);
    }

    if let Some(tap) = tap1 {
        if console.load_state(play_state).is_ok() {
            let hold = step_branch(console, PROBE_FRAMES, |f| if f < 30 { BIT_BTN1 } else { 0 });
            // Compare visible framebuffers so internal held-frame counters in RAM
            // do not cause false positives on single-shot games.
            out.btn1_hold_differs = hold.fb_hash != tap.fb_hash;
        }
        if console.load_state(play_state).is_ok() {
            let dtap = step_branch(console, PROBE_FRAMES, |f| {
                if f < 3 || (12..15).contains(&f) { BIT_BTN1 } else { 0 }
            });
            out.btn1_double_tap_differs = dtap.fb_hash != tap.fb_hash;
        }
    }

    if console.load_state(play_state).is_ok() {
        let d = step_branch(console, PROBE_FRAMES, |f| if f < 6 { BIT_BTN2 } else { 0 });
        out.btn2_reacted = d.differs_from(base);
    }
    if console.load_state(play_state).is_ok() {
        let d = step_branch(console, PROBE_FRAMES, |f| if f < 6 { BIT_BTN3 } else { 0 });
        out.btn3_reacted = d.differs_from(base);
    }
    out
}

/// What one coin + start attempt and its control probes found.
struct Attempt {
    savestate_ok: bool,
    coin_start_reacted: bool,
    best: ControlProbe,
    probe_window: usize,
}

/// From the console's state: an idle branch against a coin + start branch (window 1), then
/// the control probes at window 1, and at windows 2 and 3 when directions or `btn1` have not
/// woken up yet (stage-ready or VS intros); keeps the window with the richest response.
fn attempt_play(console: &mut Console, non_black: &mut usize, audio_peak: &mut u16) -> Attempt {
    let mut out = Attempt {
        savestate_ok: true,
        coin_start_reacted: false,
        best: ControlProbe::default(),
        probe_window: 1,
    };
    let start_state = console.save_state();
    let idle = step_branch(console, COIN_START_WINDOW1, |_| 0);
    if console.load_state(&start_state).is_err() {
        out.savestate_ok = false;
        return out;
    }
    let play1 = step_branch(console, COIN_START_WINDOW1, coin_start_bits);
    // The picture, not RAM: a board still in its power-on tests counts a coin in RAM without
    // showing it or starting a game.
    out.coin_start_reacted = play1.fb_hash != idle.fb_hash;
    *non_black = (*non_black).max(idle.non_black).max(play1.non_black);
    *audio_peak = (*audio_peak).max(idle.audio_peak).max(play1.audio_peak);
    if !out.coin_start_reacted {
        return out;
    }

    let play_state1 = console.save_state();
    out.best = probe_controls(console, &play_state1);
    out.savestate_ok = out.best.savestate_ok;
    if out.savestate_ok
        && (out.best.dirs.is_empty() || !out.best.btn1_reacted)
        && console.load_state(&play_state1).is_ok()
    {
        let play2 = step_branch(console, COIN_START_WINDOW2_DELTA, |f| match f {
            0..8 => BIT_START,
            48..56 => BIT_BTN1,
            _ => 0,
        });
        *non_black = (*non_black).max(play2.non_black);
        *audio_peak = (*audio_peak).max(play2.audio_peak);
        let play_state2 = console.save_state();
        let probe2 = probe_controls(console, &play_state2);
        if probe2.savestate_ok && probe2.score() > out.best.score() {
            out.best = probe2;
            out.probe_window = 2;
        }
        // Third fallback window (~19s total) only for games still in long climb/VS/map
        // intros (e.g. Donkey Kong, Street Fighter II).
        if !out.best.any() && console.load_state(&play_state2).is_ok() {
            let play3 = step_branch(console, COIN_START_WINDOW2_DELTA, |f| match f {
                0..8 => BIT_BTN1,
                _ => 0,
            });
            *non_black = (*non_black).max(play3.non_black);
            *audio_peak = (*audio_peak).max(play3.audio_peak);
            let play_state3 = console.save_state();
            let probe3 = probe_controls(console, &play_state3);
            if probe3.savestate_ok && probe3.score() > out.best.score() {
                out.best = probe3;
                out.probe_window = 3;
            }
        }
    }
    out
}

/// Runs the standalone input smoke test on `zip` and returns a JSON summary.
pub fn run(zip: &Path) -> Result<Value, String> {
    // The board starts with the NVRAM its first boot wrote, as in the comparison runs: a first
    // boot that sets up NVRAM waits for Start on a setup screen (Exidy 440).
    let nvram = super::cab::warm_nvram(zip);
    let settings = CoreSettings {
        crosshair: false,
        save_nvram: nvram.is_some(),
        fast_boot: true,
        rotation: RotationMode::Rot0,
        ..CoreSettings::default()
    };
    let mut console = Console::load_file(zip, settings)?;
    if let Some(bytes) = &nvram {
        console.load_battery(bytes);
    }
    let driver = console.rom_set().driver_id;

    // 1. Settle post-boot title / attract screen.
    let title = step_branch(&mut console, TITLE_SETTLE_FRAMES, |_| 0);
    let mut non_black = title.non_black;
    let mut audio_peak = title.audio_peak;
    let mut savestate_ok;
    let mut boot_wait = 0usize;
    let mut coin_start_reacted = false;
    let mut best = ControlProbe::default();
    let mut probe_window = 1usize;

    // 2 and 3, from later starting points while the board is still within its boot and
    // coin, start or the controls have not reacted yet.
    loop {
        let title_state = console.save_state();
        let attempt = attempt_play(&mut console, &mut non_black, &mut audio_peak);
        savestate_ok = attempt.savestate_ok;
        if attempt.coin_start_reacted
            && (!coin_start_reacted || attempt.best.score() > best.score())
        {
            coin_start_reacted = true;
            best = attempt.best;
            probe_window = attempt.probe_window;
        }
        if (coin_start_reacted && best.any())
            || !savestate_ok
            || boot_wait >= BOOT_WAIT_LIMIT
            || console.load_state(&title_state).is_err()
        {
            break;
        }
        // One Start press on the way: a setup screen after power on (Exidy 440: "E2 PROM
        // INITIALIZED, PRESS START BUTTON TO CONTINUE") waits for it; without credits it
        // starts nothing elsewhere.
        let later = step_branch(&mut console, BOOT_STEP_FRAMES, |f| {
            if (150..158).contains(&f) { BIT_START } else { 0 }
        });
        non_black = non_black.max(later.non_black);
        audio_peak = audio_peak.max(later.audio_peak);
        boot_wait += BOOT_STEP_FRAMES;
    }

    let verdict = if non_black == 0 {
        "BLANK"
    } else if !savestate_ok {
        "NO_STATE"
    } else if !coin_start_reacted {
        "NO_CS"
    } else if !best.any() {
        "NO_PLAY"
    } else {
        "OK"
    };

    let summary = format_summary(
        verdict,
        coin_start_reacted,
        &best.dirs,
        best.btn1_reacted,
        best.btn1_hold_differs,
        best.btn1_double_tap_differs,
        best.btn2_reacted,
        best.btn3_reacted,
        audio_peak == 0,
    );

    Ok(json!({
        "driver": driver,
        "verdict": verdict,
        "summary": summary,
        "probe_window": probe_window,
        "boot_wait_frames": boot_wait,
        "non_black": non_black,
        "audio_peak": audio_peak,
        "savestate_ok": savestate_ok,
        "coin_start_reacted": coin_start_reacted,
        "dirs": best.dirs,
        "btn1_reacted": best.btn1_reacted,
        "btn1_hold_differs": best.btn1_hold_differs,
        "btn1_double_tap_differs": best.btn1_double_tap_differs,
        "btn2_reacted": best.btn2_reacted,
        "btn3_reacted": best.btn3_reacted,
    }))
}

#[allow(clippy::too_many_arguments)]
fn format_summary(
    verdict: &str,
    coin_start: bool,
    dirs: &[&str],
    btn1: bool,
    btn1_hold: bool,
    btn1_dtap: bool,
    btn2: bool,
    btn3: bool,
    silent: bool,
) -> String {
    if matches!(verdict, "BLANK" | "NO_STATE") {
        return verdict.to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    if coin_start {
        parts.push("cs".into());
    } else {
        parts.push("NO_CS".into());
    }
    if !dirs.is_empty() {
        let mut d = String::new();
        for &(name, ch) in &[("up", 'u'), ("down", 'd'), ("left", 'l'), ("right", 'r')] {
            if dirs.contains(&name) {
                d.push(ch);
            }
        }
        parts.push(d);
    }
    if btn1 {
        let mode = if btn1_hold { "hold" } else { "edge" };
        if btn1_dtap {
            parts.push(format!("b1({mode},x2)"));
        } else {
            parts.push(format!("b1({mode})"));
        }
    }
    if btn2 {
        parts.push("b2".into());
    }
    if btn3 {
        parts.push("b3".into());
    }
    if silent {
        parts.push("silent".into());
    }
    parts.join("+")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_formats_edge_vs_hold_and_controls_clearly() {
        assert_eq!(
            format_summary("OK", true, &["left", "right"], true, false, true, false, false, false),
            "cs+lr+b1(edge,x2)"
        );
        assert_eq!(
            format_summary(
                "OK",
                true,
                &["up", "down", "left", "right"],
                true,
                true,
                true,
                true,
                false,
                false
            ),
            "cs+udlr+b1(hold,x2)+b2"
        );
        assert_eq!(
            format_summary("NO_CS", false, &[], false, false, false, false, false, true),
            "NO_CS+silent"
        );
        assert_eq!(
            format_summary("BLANK", false, &[], false, false, false, false, false, true),
            "BLANK"
        );
    }

    #[test]
    fn coin_start_sequence_pulses_coin_start_and_confirm_cleanly() {
        assert_eq!(coin_start_bits(0), BIT_COIN);
        assert_eq!(coin_start_bits(30), BIT_COIN);
        assert_eq!(coin_start_bits(60), BIT_START);
        assert_eq!(coin_start_bits(90), BIT_BTN1);
        assert_eq!(coin_start_bits(150), BIT_START);
        assert_eq!(coin_start_bits(230), BIT_BTN1);
        assert_eq!(coin_start_bits(300), 0);
    }
}
