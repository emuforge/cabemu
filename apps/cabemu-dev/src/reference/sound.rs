//! Sound: level, clipping, balance, onset and spectrum of cabemu's against MAME's.

use serde_json::{Value, json};

use super::whole;

/// 16-bit stereo sound.
pub struct Wav {
    pub rate: u32,
    pub left: Vec<f64>,
    pub right: Vec<f64>,
}

impl Wav {
    /// A 16-bit PCM WAV file. Of a board with more than three speakers, the left side is the mean of
    /// the first, third and so on, and the right one of the others. With three, both sides have the
    /// third.
    pub fn parse(b: &[u8]) -> Option<Self> {
        if b.len() < 12 || &b[0..4] != b"RIFF" || &b[8..12] != b"WAVE" {
            return None;
        }
        let (mut pos, mut channels, mut rate, mut bits) = (12, 0u16, 0u32, 0u16);
        while pos + 8 <= b.len() {
            let id = &b[pos..pos + 4];
            let len = u32::from_le_bytes(b[pos + 4..pos + 8].try_into().ok()?) as usize;
            let body = &b[pos + 8..(pos + 8 + len).min(b.len())];
            if id == b"fmt " && body.len() >= 16 {
                channels = u16::from_le_bytes([body[2], body[3]]);
                rate = u32::from_le_bytes(body[4..8].try_into().ok()?);
                bits = u16::from_le_bytes([body[14], body[15]]);
            } else if id == b"data" && bits == 16 && channels > 0 {
                let s: Vec<f64> = body
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .map(|p| f64::from(i16::from_le_bytes(*p)))
                    .collect();
                return Some(if channels == 1 {
                    Wav { rate, left: s.clone(), right: s }
                } else {
                    // Two speakers and a subwoofer, which both sides hear.
                    if channels == 3 {
                        let side =
                            |i: usize| s.as_chunks::<3>().0.iter().map(|f| f[i] + f[2]).collect();
                        return Some(Wav { rate, left: side(0), right: side(1) });
                    }
                    let side = |first: usize| {
                        let count = (usize::from(channels) - first).div_ceil(2) as f64;
                        s.chunks_exact(usize::from(channels))
                            .map(|f| f.iter().skip(first).step_by(2).sum::<f64>() / count)
                            .collect()
                    };
                    Wav { rate, left: side(0), right: side(1) }
                });
            }
            pos += 8 + len + (len & 1);
        }
        None
    }

    /// Writes it as a 16-bit stereo WAV file.
    pub fn write(&self, path: &std::path::Path) -> Result<(), String> {
        let samples: Vec<i16> =
            self.left.iter().zip(&self.right).flat_map(|(&l, &r)| [l as i16, r as i16]).collect();
        crate::write_wav(&path.to_string_lossy(), &samples, self.rate)
    }

    /// Interleaved stereo samples.
    pub fn from_interleaved(rate: u32, s: &[i16]) -> Self {
        let n = s.len() / 2;
        Wav {
            rate,
            left: (0..n).map(|i| f64::from(s[2 * i])).collect(),
            right: (0..n).map(|i| f64::from(s[2 * i + 1])).collect(),
        }
    }
}

const BANDS: [(&str, f64, f64); 8] = [
    ("<125", 0.0, 125.0),
    ("125-250", 125.0, 250.0),
    ("250-500", 250.0, 500.0),
    ("500-1000", 500.0, 1000.0),
    ("1000-2000", 1000.0, 2000.0),
    ("2000-4000", 2000.0, 4000.0),
    ("4000-8000", 4000.0, 8000.0),
    (">8000", 8000.0, 1e9),
];

pub fn round(x: f64, d: i32) -> f64 {
    let p = 10f64.powi(d);
    (x * p).round() / p
}

fn mean_std(v: &[f64]) -> (f64, f64) {
    if v.is_empty() {
        return (0.0, 0.0);
    }
    let n = v.len() as f64;
    let mean = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - mean) * (x - mean)).sum::<f64>() / n;
    (mean, var.max(0.0).sqrt())
}

fn phase(rate: u32, l: &[f64], r: &[f64]) -> Value {
    let n = l.len().min(r.len());
    if n == 0 {
        return json!({"duration_s": 0.0, "peak": 0, "dc_offset": 0.0, "rms": 0.0, "ac_rms": 0.0,
            "clip_count": 0, "clip_ratio": 0.0, "lr_ratio": 1.0, "zcr_hz": 0.0});
    }
    let (l, r) = (&l[..n], &r[..n]);
    let (lm, ls) = mean_std(l);
    let (rm, rs) = mean_std(r);
    let dc = 0.5 * (lm + rm);
    let total = (n * 2) as f64;
    let rms = ((l.iter().map(|x| x * x).sum::<f64>() + r.iter().map(|x| x * x).sum::<f64>())
        / total)
        .sqrt();
    let ac = ((l.iter().map(|x| (x - dc).powi(2)).sum::<f64>()
        + r.iter().map(|x| (x - dc).powi(2)).sum::<f64>())
        / total)
        .sqrt();
    let peak = l.iter().chain(r).fold(0.0f64, |a, x| a.max(x.abs()));
    let clips = l.iter().chain(r).filter(|x| x.abs() >= 32760.0).count();
    let mut zcr = 0;
    let mut last = 0.0f64;
    for i in 0..n {
        let s = (l[i] - dc + r[i] - dc).signum();
        let s = if l[i] - dc + r[i] - dc == 0.0 { 0.0 } else { s };
        if s != 0.0 {
            if last != 0.0 && s != last {
                zcr += 1;
            }
            last = s;
        }
    }
    let hi = ls.max(rs);
    let lr = if hi < 1e-6 { 1.0 } else { ls.min(rs) / hi };
    let zcr_hz = if n > 1 { f64::from(zcr) * f64::from(rate) / (2.0 * n as f64) } else { 0.0 };
    json!({
        "duration_s": round(n as f64 / f64::from(rate.max(1)), 3),
        "peak": peak.round() as i64,
        "dc_offset": round(dc, 1),
        "rms": round(rms, 1),
        "ac_rms": round(ac, 1),
        "clip_count": clips,
        "clip_ratio": round(clips as f64 / total, 4),
        "lr_ratio": round(lr, 4),
        "zcr_hz": round(zcr_hz, 1),
    })
}

fn window_ac(mono: &[f64], win: usize) -> Vec<f64> {
    mono.chunks_exact(win).map(|c| mean_std(c).1).collect()
}

fn onset(w: &Wav, start_sec: f64, idle_ac: f64) -> Option<f64> {
    let start = (start_sec * f64::from(w.rate)).round().max(0.0) as usize;
    let win = ((f64::from(w.rate) / 60.0).round() as usize).max(64);
    let n = w.left.len().min(w.right.len());
    if start >= n {
        return None;
    }
    let thresh = if idle_ac < 150.0 { (idle_ac * 2.5).max(30.0) } else { 30.0 };
    let mono: Vec<f64> = (start..n).map(|i| 0.5 * (w.left[i] + w.right[i])).collect();
    window_ac(&mono, win)
        .iter()
        .position(|&a| a > thresh)
        .map(|k| round((k * win) as f64 * 1000.0 / f64::from(w.rate), 1))
}

/// Power spectrum of `x` (length a power of two), bins 0..len/2.
pub fn power(x: &[f64]) -> Vec<f64> {
    let n = x.len();
    let mut re = x.to_vec();
    let mut im = vec![0.0; n];
    let mut j = 0;
    for i in 1..n {
        let mut bit = n >> 1;
        while j & bit != 0 {
            j ^= bit;
            bit >>= 1;
        }
        j ^= bit;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let mut len = 2;
    while len <= n {
        let ang = -2.0 * std::f64::consts::PI / len as f64;
        let (wr, wi) = (ang.cos(), ang.sin());
        for i in (0..n).step_by(len) {
            let (mut cr, mut ci) = (1.0, 0.0);
            for k in 0..len / 2 {
                let (ur, ui) = (re[i + k], im[i + k]);
                let vr = re[i + k + len / 2] * cr - im[i + k + len / 2] * ci;
                let vi = re[i + k + len / 2] * ci + im[i + k + len / 2] * cr;
                re[i + k] = ur + vr;
                im[i + k] = ui + vi;
                re[i + k + len / 2] = ur - vr;
                im[i + k + len / 2] = ui - vi;
                let nr = cr * wr - ci * wi;
                ci = cr * wi + ci * wr;
                cr = nr;
            }
        }
        len <<= 1;
    }
    (0..n / 2).map(|k| re[k] * re[k] + im[k] * im[k]).collect()
}

fn spectral(w: &Wav, start_sec: f64) -> Value {
    let empty = json!({"active_seconds": 0.0, "spectral_centroid_hz": 0.0, "hf_energy_ratio": 0.0,
        "envelope_tempo_hz": 0.0, "band_energy": BANDS.iter().map(|b| (b.0.to_string(), json!(0.0))).collect::<serde_json::Map<_, _>>()});
    let start = (start_sec * f64::from(w.rate)).round().max(0.0) as usize;
    let n = w.left.len().min(w.right.len());
    if start >= n || n - start < 1024 {
        return empty;
    }
    let mono: Vec<f64> = (start..n).map(|i| 0.5 * (w.left[i] + w.right[i])).collect();
    let frame_len = ((f64::from(w.rate) / 60.0).round() as usize).max(64);
    let env = window_ac(&mono, frame_len);
    let active: Vec<usize> = (0..env.len())
        .filter(|&k| env[k] > 25.0 && k * frame_len + 1024 <= mono.len())
        .map(|k| k * frame_len)
        .collect();
    if active.is_empty() {
        return empty;
    }
    let fft_n = 1024;
    let chosen: Vec<usize> = if active.len() <= 24 {
        active.clone()
    } else {
        let step = active.len() as f64 / 24.0;
        (0..24).map(|i| active[(i as f64 * step) as usize]).collect()
    };
    let mut p = vec![0.0; fft_n / 2];
    for &o in &chosen {
        let seg = &mono[o..o + fft_n];
        let mean = seg.iter().sum::<f64>() / fft_n as f64;
        let x: Vec<f64> = (0..fft_n)
            .map(|i| {
                (seg[i] - mean)
                    * 0.5
                    * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / (fft_n - 1) as f64).cos())
            })
            .collect();
        for (k, v) in power(&x).into_iter().enumerate() {
            p[k] += v;
        }
    }
    let bin = f64::from(w.rate) / fft_n as f64;
    let total: f64 = p[1..].iter().sum();
    let (centroid, hf, bands) = if total <= 1e-12 {
        (
            0.0,
            0.0,
            BANDS.iter().map(|b| (b.0.to_string(), json!(0.0))).collect::<serde_json::Map<_, _>>(),
        )
    } else {
        let c = (1..p.len()).map(|k| k as f64 * bin * p[k]).sum::<f64>() / total;
        let h =
            (1..p.len()).filter(|&k| k as f64 * bin >= 2000.0).map(|k| p[k]).sum::<f64>() / total;
        let b = BANDS
            .iter()
            .map(|(name, lo, hi)| {
                let s: f64 = (1..p.len())
                    .filter(|&k| (k as f64 * bin) >= *lo && (k as f64 * bin) < *hi)
                    .map(|k| p[k])
                    .sum();
                (name.to_string(), json!(round(s / total, 4)))
            })
            .collect();
        (c, h, b)
    };
    let env_active: Vec<f64> = env.iter().copied().filter(|&v| v > 15.0).collect();
    let mut tempo = 0.0;
    if env_active.len() >= 32 {
        let mut en = 1;
        while en < env_active.len() && en < 1024 {
            en <<= 1;
        }
        let seg = &env_active[..en.min(env_active.len())];
        let mean = seg.iter().sum::<f64>() / seg.len() as f64;
        let mut x = vec![0.0; en];
        for (i, v) in seg.iter().enumerate() {
            let wv = 0.5
                * (1.0
                    - (2.0 * std::f64::consts::PI * i as f64 / (seg.len().max(2) - 1) as f64)
                        .cos());
            x[i] = (v - mean) * wv;
        }
        let pw = power(&x);
        let (mut ps, mut fs) = (0.0, 0.0);
        for (k, v) in pw.iter().enumerate().skip(1) {
            let f = k as f64 * 60.0 / en as f64;
            if (0.5..=25.0).contains(&f) {
                ps += v;
                fs += f * v;
            }
        }
        if ps > 1e-12 {
            tempo = fs / ps;
        }
    }
    json!({
        "active_seconds": round(active.len() as f64 / 60.0, 2),
        "spectral_centroid_hz": round(centroid, 1),
        "hf_energy_ratio": round(hf, 4),
        "envelope_tempo_hz": round(tempo, 2),
        "band_energy": bands,
    })
}

fn figures(w: &Wav, split_sec: f64) -> Value {
    let split = ((split_sec * f64::from(w.rate)).round() as usize).min(w.left.len());
    let idle = phase(w.rate, &w.left[..split], &w.right[..split.min(w.right.len())]);
    let ingame = phase(w.rate, &w.left[split..], &w.right[split.min(w.right.len())..]);
    let idle_ac = idle["ac_rms"].as_f64().unwrap_or(0.0);
    json!({"idle": idle, "ingame": ingame, "onset_ms": onset(w, split_sec, idle_ac), "spectral": spectral(w, split_sec)})
}

/// Where the two recordings are in step.
pub struct Span {
    /// Frames before the first input, and after it.
    pub attract: i64,
    pub play: i64,
    /// cabemu's frame for MAME's frame 0.
    pub offset: i64,
}

impl Span {
    /// The whole attract mode and the whole of play, each over the same windows of both recordings.
    fn whole(&self, cab: &Wav, mame: &Wav) -> Value {
        let frames = self.attract + self.play + self.offset.max(0);
        let frame = cab.left.len() as f64 / f64::from(cab.rate.max(1)) / frames.max(1) as f64;
        let part = |from: i64, frames: i64| {
            // Both start late enough for an offset either way.
            let from = from.max(-self.offset);
            let at = |f: i64| f as f64 * frame;
            whole::compare(cab, at(from + self.offset), mame, at(from), at(frames - 1))
        };
        json!({"attract": part(0, self.attract + self.offset.min(0)), "play": part(self.attract, self.play)})
    }
}

/// cabemu's sound against MAME's, before and after the first input, and the symptoms.
pub fn compare(cab: &Wav, mame: &Wav, span: &Span) -> Value {
    let attract = span.attract;
    let split = attract as f64 / 60.0;
    let c = figures(cab, split);
    let m = figures(mame, split);
    let f = |v: &Value, path: &[&str]| -> f64 {
        path.iter().fold(v, |v, k| &v[*k]).as_f64().unwrap_or(0.0)
    };
    let ratio = |a: f64, b: f64| if b <= 1e-6 { Value::Null } else { json!(round(a / b, 3)) };
    let keys: Vec<&str> = BANDS.iter().map(|b| b.0).collect();
    let cb: Vec<f64> = keys.iter().map(|k| f(&c, &["spectral", "band_energy", k])).collect();
    let mb: Vec<f64> = keys.iter().map(|k| f(&m, &["spectral", "band_energy", k])).collect();
    let cosine = |a: &[f64], b: &[f64]| {
        let dot: f64 = a.iter().zip(b).map(|(x, y)| x * y).sum();
        let na = a.iter().map(|x| x * x).sum::<f64>().sqrt();
        let nb = b.iter().map(|x| x * x).sum::<f64>().sqrt();
        if na < 1e-9 || nb < 1e-9 { 0.0 } else { round(dot / (na * nb), 4) }
    };
    let onset_delta = match (c["onset_ms"].as_f64(), m["onset_ms"].as_f64()) {
        (Some(a), Some(b)) => json!(round(a - b, 1)),
        _ => Value::Null,
    };
    let diff = json!({
        "ingame_ac_rms_ratio": ratio(f(&c, &["ingame", "ac_rms"]), f(&m, &["ingame", "ac_rms"])),
        "active_seconds_ratio": ratio(f(&c, &["spectral", "active_seconds"]), f(&m, &["spectral", "active_seconds"])),
        "onset_delta_ms": onset_delta,
        "centroid_ratio": ratio(f(&c, &["spectral", "spectral_centroid_hz"]), f(&m, &["spectral", "spectral_centroid_hz"])),
        "zcr_ratio": ratio(f(&c, &["ingame", "zcr_hz"]), f(&m, &["ingame", "zcr_hz"])),
        "envelope_tempo_ratio": ratio(f(&c, &["spectral", "envelope_tempo_hz"]), f(&m, &["spectral", "envelope_tempo_hz"])),
        "spectral_cosine_sim": cosine(&cb, &mb),
        "low_band_cosine_sim": cosine(&cb[..5], &mb[..5]),
    });
    let whole = span.whole(cab, mame);
    let symptoms = symptoms(&c, &m, &diff, &whole["play"]);
    json!({"cabemu_sample_rate": cab.rate, "mame_sample_rate": mame.rate, "split_sec": round(split, 2),
        "cabemu": c, "mame": m, "diff": diff, "whole": whole, "symptoms": symptoms})
}

fn symptoms(c: &Value, m: &Value, d: &Value, whole: &Value) -> Vec<String> {
    let g =
        |v: &Value, p: &[&str]| -> f64 { p.iter().fold(v, |v, k| &v[*k]).as_f64().unwrap_or(0.0) };
    let (ci, mi) = (&c["ingame"], &m["ingame"]);
    let mut out = Vec::new();
    let is_silent = g(ci, &["ac_rms"]) < 5.0 && g(mi, &["ac_rms"]) >= 40.0;
    if is_silent {
        out.push(format!(
            "AUDIO_SILENT: cabemu ingame ac_rms={} vs MAME {}",
            ci["ac_rms"], mi["ac_rms"]
        ));
    } else if g(mi, &["ac_rms"]) >= 40.0 {
        let c_act = g(c, &["spectral", "active_seconds"]);
        let m_act = g(m, &["spectral", "active_seconds"]);
        if m_act >= 2.0 && c_act / m_act < 0.35 {
            out.push(format!(
                "AUDIO_SHORT: cabemu active {c_act:.2}s vs MAME {m_act:.2}s ({:.2}x)",
                c_act / m_act
            ));
        }
    }
    if g(ci, &["dc_offset"]).abs() > 2000.0 && g(mi, &["dc_offset"]).abs() < 1000.0 {
        out.push(format!(
            "AUDIO_DC_OFFSET: cabemu dc={} vs MAME {}",
            ci["dc_offset"], mi["dc_offset"]
        ));
    }
    let (cc, mc) = (g(ci, &["clip_ratio"]), g(mi, &["clip_ratio"]));
    if cc > 0.01 && cc > (mc * 3.0).max(0.005) {
        out.push(format!("AUDIO_CLIPPING: cabemu clip_ratio={cc:.4} vs MAME {mc:.4}"));
    }
    if g(c, &["idle", "ac_rms"]) > 300.0 && g(m, &["idle", "ac_rms"]) < 100.0 {
        out.push(format!(
            "AUDIO_IDLE_NOISE: cabemu idle ac_rms={} vs MAME {}",
            c["idle"]["ac_rms"], m["idle"]["ac_rms"]
        ));
    }
    if g(ci, &["ac_rms"]) >= 50.0 && g(ci, &["lr_ratio"]) < 0.05 && g(mi, &["lr_ratio"]) > 0.30 {
        out.push(format!(
            "AUDIO_DEAD_CHANNEL: cabemu lr_ratio={} vs MAME {}",
            ci["lr_ratio"], mi["lr_ratio"]
        ));
    }
    if d["onset_delta_ms"].as_f64().is_some_and(|x| x > 400.0) {
        out.push(format!("AUDIO_DELAYED: cabemu onset {} ms behind MAME", d["onset_delta_ms"]));
    }
    if g(ci, &["ac_rms"]) >= 40.0 && g(mi, &["ac_rms"]) >= 40.0 {
        let active = g(c, &["spectral", "active_seconds"]) >= 1.5
            && g(m, &["spectral", "active_seconds"]) >= 1.5;
        if let Some(r) = d["envelope_tempo_ratio"].as_f64().filter(|_| active) {
            if r < 0.55 {
                out.push(format!("AUDIO_TEMPO_SLOW: envelope modulation {r:.2}x of MAME"));
            } else if r > 1.85 {
                out.push(format!("AUDIO_TEMPO_FAST: envelope modulation {r:.2}x of MAME"));
            }
        }
    }
    // The same windows of both recordings: a level and a tone that can be trusted.
    if let Some(r) =
        whole["level_ratio"].as_f64().filter(|_| whole["mame_level"].as_f64() >= Some(40.0))
    {
        if r < 0.7 {
            out.push(format!("AUDIO_LEVEL_LOW: {r:.2}x of MAME over all of play"));
        } else if r > 1.4 {
            out.push(format!("AUDIO_LEVEL_HIGH: {r:.2}x of MAME over all of play"));
        }
        if let Some(t) = whole["tone_db"].as_f64().filter(|t| *t > 3.0) {
            out.push(format!("AUDIO_TONE: third octaves {t:.1} dB apart beside the level"));
        }
    }
    out
}
