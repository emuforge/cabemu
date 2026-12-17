//! Pictures: lining cabemu's up with MAME's, and how much of each differs.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use serde_json::{Value, json};

use super::mame::Frame;

/// A channel differing by more than this is a different pixel (palette rounding stays under).
const TOLERANCE: i16 = 24;
/// Up to this share of differing pixels two pictures are the same, and up to NEAR near (a few
/// stars or a flickering sprite).
const SAME: f64 = 0.001;
const NEAR: f64 = 0.02;

/// How cabemu's picture lines up with MAME's on one axis: a scale (MAME's larger by a whole
/// factor: shrink it; cabemu's: take every n-th; 0: stretch) and an offset in pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    scale: i64,
    shift: i64,
}

/// The geometry for rows (y) and columns (x).
pub type Geometry = (Axis, Axis);

fn axes(c: usize, m: usize) -> Vec<Axis> {
    let (c, m) = (c as i64, m as i64);
    if c == m {
        vec![Axis { scale: 1, shift: 0 }]
    } else if m % c == 0 {
        vec![Axis { scale: m / c, shift: 0 }]
    } else if c % m == 0 {
        vec![Axis { scale: -(c / m), shift: 0 }]
    } else if (c - m).abs() <= 24 {
        let d = (c - m).abs();
        (-d..=d).map(|shift| Axis { scale: 1, shift }).collect()
    } else {
        vec![Axis { scale: 0, shift: 0 }]
    }
}

fn geometries(c: &Frame, m: &Frame) -> Vec<Geometry> {
    let ys = axes(c.h, m.h);
    let xs = axes(c.w, m.w);
    // Reject 90-degree orientation mismatches, but allow whole-number axis scaling (e.g.
    // Galaxian's 3x horizontal scale turning 216x224 into 648x224 in MAME).
    let whole_scale = xs.iter().any(|a| a.scale != 0)
        && ys.iter().any(|a| a.scale != 0)
        && (c.w != m.h || c.h != m.w);
    if !whole_scale && (c.w > c.h) != (m.w > m.h) && c.w != c.h && m.w != m.h {
        return Vec::new();
    }
    ys.iter().flat_map(|y| xs.iter().map(move |x| (*y, *x))).collect()
}

/// Both pictures on the same grid: (width, height, cabemu RGB, MAME RGB).
fn apply(c: &Frame, m: &Frame, g: Geometry) -> (usize, usize, Vec<u8>, Vec<u8>) {
    // Each axis: the length of both after scaling, and the source index for each position.
    let map = |a: Axis, cn: usize, mn: usize| -> (Vec<usize>, Vec<Vec<usize>>) {
        match a.scale {
            s if s > 1 => (
                (0..mn / s as usize).collect(),
                (0..mn / s as usize)
                    .map(|i| (i * s as usize..(i + 1) * s as usize).collect())
                    .collect(),
            ),
            s if s < 0 => {
                ((0..cn).step_by((-s) as usize).collect(), (0..mn).map(|i| vec![i]).collect())
            }
            0 => (
                (0..mn).map(|i| (i * cn / mn).min(cn - 1)).collect(),
                (0..mn).map(|i| vec![i]).collect(),
            ),
            _ => ((0..cn).collect(), (0..mn).map(|i| vec![i]).collect()),
        }
    };
    let (cy, my) = map(g.0, c.h, m.h);
    let (cx, mx) = map(g.1, c.w, m.w);
    // Crop both to their overlap, cabemu moved by the shift.
    let overlap = |a: usize, b: usize, d: i64| {
        let a0 = (-d).max(0) as usize;
        let b0 = d.max(0) as usize;
        let n = a.saturating_sub(a0).min(b.saturating_sub(b0));
        (a0, b0, n)
    };
    let (ca_y, ma_y, ny) = overlap(cy.len(), my.len(), g.0.shift);
    let (ca_x, ma_x, nx) = overlap(cx.len(), mx.len(), g.1.shift);
    let mut cv = Vec::with_capacity(nx * ny * 3);
    let mut mv = Vec::with_capacity(nx * ny * 3);
    for y in 0..ny {
        let crow = cy[ca_y + y];
        for x in 0..nx {
            let p = (crow * c.w + cx[ca_x + x]) * 3;
            cv.extend_from_slice(&c.rgb[p..p + 3]);
            // MAME's finer pixels: the brightest of each group.
            let mut best = [0u8; 3];
            let mut lum = -1i32;
            for &sy in &my[ma_y + y] {
                for &sx in &mx[ma_x + x] {
                    let q = (sy * m.w + sx) * 3;
                    let l = i32::from(m.rgb[q]) + i32::from(m.rgb[q + 1]) + i32::from(m.rgb[q + 2]);
                    if l > lum {
                        lum = l;
                        best.copy_from_slice(&m.rgb[q..q + 3]);
                    }
                }
            }
            mv.extend_from_slice(&best);
        }
    }
    (nx, ny, cv, mv)
}

/// (share of pixels that differ, share of those differences one consistent colour mapping
/// explains: a palette difference rather than other content).
fn distances(c: &Frame, m: &Frame, g: Geometry) -> (f64, f64) {
    let (w, h, cv, mv) = apply(c, m, g);
    if w * h == 0 {
        return (1.0, 0.0);
    }
    let mut differ = Vec::new();
    let mut pairs: HashMap<(u32, u32), u32> = HashMap::new();
    for i in 0..w * h {
        let (a, b) = (&cv[i * 3..i * 3 + 3], &mv[i * 3..i * 3 + 3]);
        let ck = u32::from(a[0]) << 16 | u32::from(a[1]) << 8 | u32::from(a[2]);
        let mk = u32::from(b[0]) << 16 | u32::from(b[1]) << 8 | u32::from(b[2]);
        *pairs.entry((ck, mk)).or_default() += 1;
        if (0..3).any(|k| (i16::from(a[k]) - i16::from(b[k])).abs() > TOLERANCE) {
            differ.push((ck, mk));
        }
    }
    let pixels = differ.len() as f64 / (w * h) as f64;
    if differ.is_empty() {
        return (0.0, 0.0);
    }
    // For each of cabemu's colours, its most common MAME colour, when it covers 90%.
    let mut by_colour: HashMap<u32, (u32, u32, u32)> = HashMap::new(); // total, best count, best colour
    for (&(ck, mk), &n) in &pairs {
        let e = by_colour.entry(ck).or_insert((0, 0, 0));
        e.0 += n;
        if n > e.1 {
            e.1 = n;
            e.2 = mk;
        }
    }
    let consistent = |ck: u32, mk: u32| {
        by_colour.get(&ck).is_some_and(|&(t, n, best)| best == mk && n * 10 >= t * 9)
    };
    let explained = differ.iter().filter(|&&(ck, mk)| consistent(ck, mk)).count();
    (pixels, explained as f64 / differ.len() as f64)
}

fn lit(f: &Frame) -> f64 {
    let n = f.rgb.as_chunks::<3>().0.iter().filter(|p| p.iter().any(|&v| v > 32)).count();
    n as f64 / (f.w * f.h).max(1) as f64
}

fn choose(cab: &BTreeMap<i64, Frame>, mame: &BTreeMap<i64, Frame>) -> Option<Geometry> {
    let mut pairs: Vec<(&Frame, &Frame)> = mame
        .iter()
        .filter(|(f, m)| cab.contains_key(f) && lit(m) > 0.01)
        .step_by(4)
        .take(12)
        .map(|(f, m)| (&cab[f], m))
        .collect();
    if pairs.is_empty() {
        pairs = mame
            .iter()
            .filter(|(f, _)| cab.contains_key(f))
            .take(4)
            .map(|(f, m)| (&cab[f], m))
            .collect();
    }
    let (c0, m0) = pairs.first()?;
    let geos = geometries(c0, m0);
    if geos.len() <= 1 {
        return geos.first().copied();
    }
    geos.into_iter().min_by(|a, b| {
        let score = |g: Geometry| pairs.iter().map(|(c, m)| distances(c, m, g).0).sum::<f64>();
        score(*a).total_cmp(&score(*b))
    })
}

/// A compared frame: frame, state, differing share, palette share, cabemu lit, MAME lit.
type Row<'a> = (i64, &'a str, f64, f64, f64, f64);

/// Compares the pictures at each of MAME's frames, keeps up to six differing pairs as JPEG
/// in `out`, and returns the summary.
pub fn compare(
    cab: &BTreeMap<i64, Frame>,
    mame: &BTreeMap<i64, Frame>,
    attract: i64,
    out: &Path,
) -> Value {
    let Some(geo) = choose(cab, mame) else {
        return json!({"verdict": if cab.is_empty() { "CABEMU_FAILED" } else { "ORIENTATION" }});
    };
    let mut rows = Vec::new();
    for (f, m) in mame {
        let Some(c) = cab.get(f) else { continue };
        let (pixels, palette) = distances(c, m, geo);
        let state = if pixels <= SAME {
            "same"
        } else if pixels <= NEAR {
            "near"
        } else if palette >= 0.9 {
            "palette"
        } else {
            "different"
        };
        rows.push((*f, state, pixels, palette, lit(c), lit(m)));
    }
    let share = |pred: &dyn Fn(&Row) -> bool, rs: &[&Row]| {
        let n = rs.iter().filter(|r| pred(r)).count();
        (n as f64 / rs.len().max(1) as f64 * 1000.0).round() / 1000.0
    };
    let all: Vec<_> = rows.iter().collect();
    let attract_rows: Vec<_> = rows.iter().filter(|r| r.0 < attract).collect();
    let play_rows: Vec<_> = rows.iter().filter(|r| r.0 >= attract).collect();
    let matches = |r: &Row| matches!(r.1, "same" | "near" | "palette");
    let exact = share(&|r| r.2 == 0.0, &all);
    let same = share(&matches, &all);
    let strictly = share(&|r| r.1 == "same", &all);
    let palette = share(&|r| r.1 == "palette", &all);
    let blank = rows.iter().filter(|r| r.4 < 0.01 && r.5 > 0.05).count();
    let verdict = if blank >= rows.len() / 2 && !rows.is_empty() {
        "BLANK"
    } else if exact == 1.0 {
        "EXACT"
    } else if strictly == 1.0 {
        "SAME"
    } else if same == 1.0 {
        "CLOSE"
    } else if same >= 0.5 {
        "PARTLY"
    } else {
        "DIFFERENT"
    };
    let mut differing: Vec<_> = rows.iter().filter(|r| !matches!(r.1, "same" | "near")).collect();
    if differing.is_empty() {
        differing = rows.iter().filter(|r| r.1 == "near").collect();
    }
    let step = (differing.len() / 6).max(1);
    for r in differing.iter().step_by(step).take(6) {
        let (w, h, cv, mv) = apply(&cab[&r.0], &mame[&r.0], geo);
        let mut both = Vec::with_capacity(w * h * 6);
        for y in 0..h {
            both.extend_from_slice(&cv[y * w * 3..(y + 1) * w * 3]);
            both.extend_from_slice(&mv[y * w * 3..(y + 1) * w * 3]);
        }
        let path = out.join(format!("cabemu_vs_mame_{:04}.jpg", r.0));
        if let Ok(enc) = jpeg_encoder::Encoder::new_file(&path, 90) {
            let _ = enc.encode(&both, (w * 2) as u16, h as u16, jpeg_encoder::ColorType::Rgb);
        }
    }
    let first = rows.iter().find(|r| !matches(r)).map(|r| r.0);
    let c0 = cab.values().next();
    let m0 = mame.values().next();
    json!({
        "verdict": verdict,
        "palette_off": palette > 0.2,
        "exact": exact,
        "same": same,
        "strictly_same": strictly,
        "near": share(&|r| r.1 == "near", &all),
        "palette": palette,
        "attract_same": share(&matches, &attract_rows),
        "play_same": share(&matches, &play_rows),
        "first_divergence": first,
        "sizes": {"cabemu": c0.map(|f| [f.w, f.h]), "mame": m0.map(|f| [f.w, f.h])},
        "checkpoints": rows.iter().map(|r| json!({"frame": r.0, "state": r.1,
            "pixels": (r.2 * 10000.0).round() / 10000.0, "palette": (r.3 * 1000.0).round() / 1000.0})).collect::<Vec<_>>(),
    })
}
