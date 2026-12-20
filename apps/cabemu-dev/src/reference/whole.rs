//! Sound over a whole stretch of play: the same windows of time in both recordings, below 8 kHz,
//! as a level for each emulator and how far apart each octave is.
//!
//! The figures in `sound.rs` come from 24 short windows that each emulator picks for itself, so
//! they move by a tenth or more when nothing has changed. These take every window. They stop at
//! 8 kHz because MAME's output resampler takes the treble away from there on, though its chips make
//! it.

use serde_json::{Map, Value, json};

use super::sound::{Wav, power, round};

/// Length of a window in seconds.
const WINDOW: f64 = 0.085;
/// Samples of a transform: twice a window's at 48 kHz, so that a tone's flanks are smooth.
const TRANSFORM: usize = 8192;
/// Octaves, the first from 20 Hz.
const OCTAVES: [(&str, f64, f64); 7] = [
    ("<125", 20.0, 125.0),
    ("125-250", 125.0, 250.0),
    ("250-500", 250.0, 500.0),
    ("500-1000", 500.0, 1000.0),
    ("1000-2000", 1000.0, 2000.0),
    ("2000-4000", 2000.0, 4000.0),
    ("4000-8000", 4000.0, 8000.0),
];
/// Third octaves from 63 Hz to 8 kHz.
const THIRDS: usize = 21;
/// Thirds and octaves with less of MAME's power than this are not compared.
const FAINT: f64 = 1e-4;
/// A level below which a recording is silent: 1 of 32768.
const SILENT: f64 = 1.0;

/// Mean square in each band of `bounds`, over the windows of `seconds` from `start`.
fn powers(w: &Wav, start: f64, seconds: f64, bounds: &[(f64, f64)]) -> (usize, Vec<f64>) {
    let rate = f64::from(w.rate);
    let len = ((WINDOW * rate) as usize).clamp(2, TRANSFORM);
    let shape: Vec<f64> = (0..len)
        .map(|i| 0.5 - 0.5 * (std::f64::consts::TAU * i as f64 / len as f64).cos())
        .collect();
    let energy: f64 = shape.iter().map(|v| v * v).sum();
    let n = w.left.len().min(w.right.len());
    let windows = (seconds / WINDOW) as usize;
    let bin = rate / TRANSFORM as f64;
    let mut sum = vec![0.0; bounds.len()];
    for k in 0..windows {
        let at = ((start + k as f64 * WINDOW) * rate).round().max(0.0) as usize;
        // Left and right apart: what is in both with opposite signs is heard.
        for side in [&w.left, &w.right] {
            let seg = side.get(at.min(n)..(at + len).min(n)).unwrap_or(&[]);
            if seg.is_empty() || seg.iter().all(|v| *v == seg[0]) {
                continue;
            }
            let mean = seg.iter().sum::<f64>() / seg.len() as f64;
            let mut x = vec![0.0; TRANSFORM];
            for ((to, v), s) in x.iter_mut().zip(seg).zip(&shape) {
                *to = (v - mean) * s;
            }
            let p = power(&x);
            for (total, &(lo, hi)) in sum.iter_mut().zip(bounds) {
                // Bin k covers k - 0.5 to k + 0.5; one on an edge is shared out, so that the bands
                // are the same at every rate.
                let (from, to) = (lo / bin + 0.5, (hi / bin + 0.5).min(p.len() as f64));
                for (k, v) in p.iter().enumerate().take(to.ceil() as usize).skip(from as usize) {
                    *total += v * ((k + 1) as f64).min(to) - v * (k as f64).max(from);
                }
            }
        }
    }
    let scale = 2.0 / (TRANSFORM as f64 * energy * 2.0 * windows.max(1) as f64);
    (windows, sum.into_iter().map(|v| v * scale).collect())
}

/// cabemu's sound from `cab_start` against MAME's from `mame_start`, `seconds` of each.
pub fn compare(cab: &Wav, cab_start: f64, mame: &Wav, mame_start: f64, seconds: f64) -> Value {
    let octaves: Vec<(f64, f64)> = OCTAVES.iter().map(|o| (o.1, o.2)).collect();
    let thirds: Vec<(f64, f64)> = (0..THIRDS)
        .map(|k| (62.5 * 2f64.powf(k as f64 / 3.0), 62.5 * 2f64.powf((k + 1) as f64 / 3.0)))
        .collect();
    let bounds: Vec<(f64, f64)> = octaves.iter().chain(&thirds).copied().collect();
    let (windows, c) = powers(cab, cab_start, seconds, &bounds);
    let (_, m) = powers(mame, mame_start, seconds, &bounds);
    let total = |p: &[f64]| p[..octaves.len()].iter().sum::<f64>();
    let (ct, mt) = (total(&c), total(&m));
    let (cl, ml) = (ct.sqrt(), mt.sqrt());
    let mut out = json!({
        "windows": windows,
        "cabemu_level": round(cl, 1),
        "mame_level": round(ml, 1),
    });
    if cl < SILENT || ml < SILENT {
        return out;
    }
    let decibels = |a: f64, b: f64| 10.0 * ((a + 1e-3) / (b + 1e-3)).log10();
    let loud = |p: f64| p > mt * FAINT;
    let mut apart = Map::new();
    for (k, o) in OCTAVES.iter().enumerate().filter(|(k, _)| loud(m[*k])) {
        apart.insert(o.0.to_string(), json!(round(decibels(c[k], m[k]), 1)));
    }
    // Each third counts by its amplitude in MAME: a faint one is hardly heard.
    let heard: Vec<(f64, f64)> = (octaves.len()..bounds.len())
        .filter(|k| loud(m[*k]))
        .map(|k| (m[k].sqrt(), decibels(c[k], m[k])))
        .collect();
    let weight = heard.iter().map(|h| h.0).sum::<f64>().max(1e-9);
    let mean = |of: &dyn Fn(f64) -> f64| heard.iter().map(|h| h.0 * of(h.1)).sum::<f64>() / weight;
    let tone = mean(&|v| v);
    out["level_ratio"] = json!(round(cl / ml, 3));
    out["octave_db"] = Value::Object(apart);
    out["off_db"] = json!(round(mean(&|v| v.abs()), 2));
    out["tone_db"] = json!(round(mean(&|v| (v - tone).abs()), 2));
    out["band_distance"] =
        json!(round((0..octaves.len()).map(|k| (c[k] / ct - m[k] / mt).abs()).sum(), 3));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `seconds` of tones of (frequency, amplitude), after `lead` seconds of silence.
    fn tones(rate: u32, lead: f64, seconds: f64, parts: &[(f64, f64)]) -> Wav {
        let n = ((lead + seconds) * f64::from(rate)) as usize;
        let left: Vec<f64> = (0..n)
            .map(|i| {
                let t = i as f64 / f64::from(rate) - lead;
                let wave = |p: &(f64, f64)| p.1 * (std::f64::consts::TAU * p.0 * t).sin();
                if t < 0.0 { 0.0 } else { parts.iter().map(wave).sum() }
            })
            .collect();
        Wav { rate, right: left.clone(), left }
    }

    #[test]
    fn the_same_sound_at_two_rates_is_the_same() {
        let parts = [(88.0, 3_000.0), (700.0, 2_000.0), (2_800.0, 500.0)];
        let (a, b) = (tones(44_100, 0.5, 4.0, &parts), tones(48_000, 1.5, 4.0, &parts));
        let r = compare(&a, 0.5, &b, 1.5, 4.0);
        assert!((r["level_ratio"].as_f64().unwrap() - 1.0).abs() < 0.005, "{r}");
        assert!(r["off_db"].as_f64().unwrap() < 0.3, "{r}");
        assert!(r["band_distance"].as_f64().unwrap() < 0.005, "{r}");
        let rms = ((3_000f64.powi(2) + 2_000f64.powi(2) + 500f64.powi(2)) / 2.0).sqrt();
        assert!((r["mame_level"].as_f64().unwrap() / rms - 1.0).abs() < 0.01, "{r}");
    }

    #[test]
    fn a_quieter_octave_shows_in_its_own_place_and_in_the_level() {
        let a = tones(44_100, 0.0, 4.0, &[(180.0, 1_000.0), (1_500.0, 500.0)]);
        let b = tones(48_000, 0.0, 4.0, &[(180.0, 1_000.0), (1_500.0, 1_000.0)]);
        let r = compare(&a, 0.0, &b, 0.0, 4.0);
        assert!((r["octave_db"]["1000-2000"].as_f64().unwrap() + 6.0).abs() < 0.2, "{r}");
        assert!(r["octave_db"]["125-250"].as_f64().unwrap().abs() < 0.2, "{r}");
        assert!((r["level_ratio"].as_f64().unwrap() - 0.79).abs() < 0.01, "{r}");
    }

    #[test]
    fn treble_above_8_khz_changes_nothing() {
        let a = tones(44_100, 0.0, 2.0, &[(440.0, 1_000.0), (12_000.0, 4_000.0)]);
        let b = tones(44_100, 0.0, 2.0, &[(440.0, 1_000.0)]);
        let r = compare(&a, 0.0, &b, 0.0, 2.0);
        assert!((r["level_ratio"].as_f64().unwrap() - 1.0).abs() < 0.005, "{r}");
    }

    #[test]
    fn silence_has_levels_and_nothing_to_compare() {
        let quiet = tones(44_100, 0.0, 1.0, &[]);
        let r = compare(&quiet, 0.0, &tones(48_000, 0.0, 1.0, &[(440.0, 900.0)]), 0.0, 1.0);
        assert_eq!(r["cabemu_level"], 0.0);
        assert!(r["mame_level"].as_f64().unwrap() > 600.0 && r["off_db"].is_null());
    }
}
