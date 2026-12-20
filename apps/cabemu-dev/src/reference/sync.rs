//! RAM lockstep: where cabemu's work RAM sits in MAME's, the frame from which the two agree
//! after cold boot, and the first frame from which they part.

use std::collections::{HashMap, HashSet};

use serde_json::{Value, json};

/// Equal frames in a row, with RAM changing, that make a sync point.
const RUN: usize = 10;
/// The largest offset searched between the two, in frames.
const WINDOW: usize = 900;
/// Frames in step that make a sync point good enough to stop looking.
const HOLD: usize = 120;
/// Frames in a row that differ before the two count as parted.
const BLIP: usize = 8;
/// Bytes of cabemu's RAM placed on their own when the whole does not fit.
const PAGE: usize = 256;

/// Rows of equal length: one per frame.
pub struct Rows {
    pub data: Vec<u8>,
    pub width: usize,
}

impl Rows {
    pub fn len(&self) -> usize {
        self.data.len().checked_div(self.width).unwrap_or(0)
    }

    pub fn row(&self, i: usize) -> &[u8] {
        &self.data[i * self.width..(i + 1) * self.width]
    }
}

/// Which of MAME's RAM bytes each of cabemu's is compared with.
pub struct Map {
    pub cab: Vec<usize>,
    pub mame: Vec<usize>,
    pub swap: bool,
    pub how: &'static str,
}

fn distinct(b: &[u8]) -> usize {
    let mut seen = [false; 256];
    let mut n = 0;
    for &x in b {
        if !seen[usize::from(x)] {
            seen[usize::from(x)] = true;
            n += 1;
        }
    }
    n
}

fn swapped(row: &[u8], swap: bool) -> Vec<u8> {
    if !swap {
        return row.to_vec();
    }
    let mut out = row.to_vec();
    for pair in out.as_chunks_mut::<2>().0 {
        pair.swap(0, 1);
    }
    out
}

fn hash(b: &[u8]) -> u64 {
    let mut h = 0xCBF2_9CE4_8422_2325u64;
    for &x in b {
        h = (h ^ u64::from(x)).wrapping_mul(0x0100_0000_01B3);
    }
    h
}

/// The whole of cabemu's RAM in one place (at a range start first); else each PAGE bytes on
/// their own, looked up by content over all frames; else the range start where most bytes agree.
pub fn map_columns(cab: &Rows, mame: &Rows, ranges: &[(u32, u32)]) -> Option<Map> {
    let n = cab.width;
    if n == 0 {
        return None;
    }
    let mut starts = Vec::new();
    let mut off = 0usize;
    for (s, e) in ranges {
        if off + n <= mame.width {
            starts.push(off);
        }
        off += (e - s + 1) as usize;
    }
    let all = |p: usize, swap| Map {
        cab: (0..n).collect(),
        mame: (p..p + n).collect(),
        swap,
        how: "whole",
    };
    for swap in [false, true] {
        let set: HashSet<Vec<u8>> = (0..cab.len())
            .map(|j| swapped(cab.row(j), swap))
            .filter(|r| distinct(r) >= 4)
            .collect();
        let mut best: Option<(usize, usize)> = None;
        for &p in &starts {
            let hits: HashSet<&[u8]> = (0..mame.len())
                .map(|i| &mame.row(i)[p..p + n])
                .filter(|r| set.contains(*r))
                .collect();
            if !hits.is_empty() && best.is_none_or(|(h, _)| hits.len() > h) {
                best = Some((hits.len(), p));
            }
        }
        if let Some((_, p)) = best {
            return Some(all(p, swap));
        }
    }
    // Page by page.
    let page = PAGE.min(n);
    let mut best: Option<(Vec<usize>, Vec<usize>, bool)> = None;
    for swap in [false, true] {
        let mut index: HashMap<u64, Vec<usize>> = HashMap::new();
        let step = (page / 2).max(1);
        let mut start = 0;
        while start + page <= mame.width {
            for i in (0..mame.len()).step_by(2) {
                let r = &mame.row(i)[start..start + page];
                if distinct(r) >= 4 {
                    let e = index.entry(hash(r)).or_default();
                    if e.last() != Some(&start) {
                        e.push(start);
                    }
                }
            }
            start += step;
        }
        let (mut cc, mut mc) = (Vec::new(), Vec::new());
        for p0 in (0..=n - page).step_by(page) {
            let mut votes: HashMap<usize, usize> = HashMap::new();
            for j in (0..cab.len()).step_by(2) {
                let r = swapped(&cab.row(j)[p0..p0 + page], swap);
                if let Some(list) = index.get(&hash(&r)) {
                    for &s in list {
                        *votes.entry(s).or_default() += 1;
                    }
                }
            }
            if let Some((&s, &v)) = votes.iter().max_by_key(|(s, v)| (**v, usize::MAX - **s))
                && v >= 3
            {
                cc.extend(p0..p0 + page);
                mc.extend(s..s + page);
            }
        }
        if !cc.is_empty() && best.as_ref().is_none_or(|b| cc.len() > b.0.len()) {
            best = Some((cc, mc, swap));
        }
    }
    // The whole, never equal: a range start where most bytes agree with a MAME frame near by. The
    // pages win when most of them lie where it puts them (the bytes always apart left out), unless
    // they are only a few.
    let near = near_whole(cab, mame, &starts);
    if let Some((cc, mc, swap)) = best {
        let placed = |(p, s): (usize, bool)| {
            s == swap && cc.iter().zip(&mc).filter(|(c, m)| p + **c == **m).count() * 2 > cc.len()
        };
        if near.is_none_or(|at| placed(at) && cc.len() * 4 >= n) {
            // A page that most others disagree with was found by contents that two places share.
            let (cab, mame) =
                cc.iter().zip(&mc).filter(|&(&c, &m)| near.is_none_or(|(p, _)| p + c == m)).unzip();
            return Some(Map { cab, mame, swap, how: "pages" });
        }
    }
    if let Some((p, swap)) = near {
        return Some(Map { how: "near", ..all(p, swap) });
    }
    // Where most bytes agree, never equal.
    let mut best: Option<(usize, usize, bool)> = None;
    let step = (cab.len() / 40).max(1);
    for &p in &starts {
        for swap in [false, true] {
            let mut score = 0;
            for j in (30..cab.len().min(mame.len())).step_by(step) {
                let c = swapped(cab.row(j), swap);
                score += c.iter().zip(&mame.row(j)[p..p + n]).filter(|(a, b)| a == b).count();
            }
            if best.is_none_or(|(s, _, _)| score > s) {
                best = Some((score, p, swap));
            }
        }
    }
    best.map(|(_, p, swap)| Map { how: "closest", ..all(p, swap) })
}

/// Frames either side searched by `near_whole`.
const NEAR: usize = 16;
/// Share of the bytes not zero on both sides that `near_whole` needs equal.
const NEAR_EQUAL: f64 = 0.9;

/// Bytes equal and not zero, and bytes not zero on either side, between cabemu's bytes `c` at
/// frame `j` (byte order applied) and as many of MAME's from `p`, at the MAME frame within NEAR
/// frames where the most are equal and not zero. Zero on both sides says nothing of where the
/// RAM lies.
fn near_equal(c: &[u8], mame: &Rows, j: usize, p: usize) -> (usize, usize) {
    let lo = j.saturating_sub(NEAR);
    let hi = (j + NEAR).min(mame.len() - 1);
    (lo..=hi)
        .map(|i| {
            let m = &mame.row(i)[p..p + c.len()];
            let same = c.iter().zip(m).filter(|(a, b)| a == b && **a != 0).count();
            let live = c.iter().zip(m).filter(|(a, b)| **a != 0 || **b != 0).count();
            (same, live)
        })
        .max_by_key(|(same, _)| *same)
        .unwrap_or((0, 0))
}

/// The range start and byte order where cabemu's whole RAM agrees most with MAME's, each sampled
/// cabemu frame (30 over the run) against the best of MAME's within NEAR frames; when
/// NEAR_EQUAL of it agrees.
fn near_whole(cab: &Rows, mame: &Rows, starts: &[usize]) -> Option<(usize, bool)> {
    let samples: Vec<usize> = (30..cab.len().min(mame.len()))
        .step_by((cab.len() / 30).max(1))
        .filter(|&j| distinct(cab.row(j)) >= 4)
        .collect();
    let mut best: Option<(usize, usize, usize, bool)> = None;
    for swap in [false, true] {
        let rows: Vec<Vec<u8>> = samples.iter().map(|&j| swapped(cab.row(j), swap)).collect();
        for &p in starts {
            let (same, live) = rows
                .iter()
                .zip(&samples)
                .map(|(c, &j)| near_equal(c, mame, j, p))
                .fold((0, 0), |a, b| (a.0 + b.0, a.1 + b.1));
            if best.is_none_or(|(s, ..)| same > s) {
                best = Some((same, live, p, swap));
            }
        }
    }
    let (same, live, p, swap) = best?;
    (live > 0 && same as f64 >= NEAR_EQUAL * live as f64).then_some((p, swap))
}

/// cabemu's and MAME's RAM cut to the mapped bytes, frame by frame.
pub fn align(cab: &Rows, mame: &Rows, map: &Map, keep: &[usize]) -> (Rows, Rows) {
    let gather = |rows: &Rows, cols: &[usize], swap: bool| {
        let mut data = Vec::with_capacity(rows.len() * keep.len());
        for i in 0..rows.len() {
            let r = rows.row(i);
            for &k in keep {
                let c = cols[k];
                let c = if swap { c ^ 1 } else { c };
                data.push(r[c]);
            }
        }
        Rows { data, width: keep.len() }
    };
    (gather(cab, &map.cab, map.swap), gather(mame, &map.mame, false))
}

/// The sync point: (cabemu frame, MAME frame) from which RUN frames in a row are equal with
/// the RAM changing; the first that then holds HOLD frames, or else the longest.
pub fn find_sync(c: &Rows, m: &Rows, limit: usize) -> Option<(usize, usize)> {
    let mut index: HashMap<&[u8], Vec<usize>> = HashMap::new();
    for i in 0..m.len().min(limit + WINDOW) {
        index.entry(m.row(i)).or_default().push(i);
    }
    // Where each row next changes: a stretch where neither changes is equal throughout.
    let next = |r: &Rows| {
        let mut out = vec![r.len(); r.len()];
        for k in (0..r.len().saturating_sub(1)).rev() {
            out[k] = if r.row(k) == r.row(k + 1) { out[k + 1] } else { k + 1 };
        }
        out
    };
    let (cn, mn) = (next(c), next(m));
    let mut best: Option<(usize, usize, usize)> = None;
    for j in 0..c.len().min(limit) {
        let Some(list) = index.get(c.row(j)) else { continue };
        for &i in list.iter().take(64) {
            // A run that starts inside an equal run found from an earlier frame is part of it.
            if j > 0 && i > 0 && c.row(j - 1) == m.row(i - 1) {
                continue;
            }
            let mut run = 0;
            let mut seen: Vec<&[u8]> = Vec::new();
            while j + run < c.len() && i + run < m.len() && c.row(j + run) == m.row(i + run) {
                if seen.len() < 3 && !seen.contains(&m.row(i + run)) {
                    seen.push(m.row(i + run));
                }
                run += (cn[j + run] - j).min(mn[i + run] - i) - run;
            }
            if run < RUN || seen.len() < 3 {
                continue;
            }
            if run >= HOLD {
                return Some((j, i));
            }
            if best.is_none_or(|b| run > b.2) {
                best = Some((j, i, run));
            }
        }
    }
    // RAM that barely changes (a quiz board waiting for a coin) never shows three different
    // states; equal from power on in every frame of attract mode, with at least one change,
    // it is in step.
    let n = c.len().min(m.len()).min(limit);
    if best.is_none()
        && n >= HOLD
        && (0..n).all(|k| c.row(k) == m.row(k))
        && (1..n).any(|k| m.row(k) != m.row(0))
    {
        return Some((0, 0));
    }
    best.map(|(j, i, _)| (j, i))
}

/// From cabemu frame `start` (in sync), the first frame from which the RAM differs for good,
/// what differs, and the frame where other bytes start to differ (the game itself parting).
/// Frames that differ and are equal again within BLIP frames are blips.
pub fn divergence(
    c: &Rows,
    m: &Rows,
    offset: i64,
    start: usize,
    end: usize,
    addrs: &[u32],
) -> Value {
    let last = end.min(c.len()).min((m.len() as i64 + offset).max(0) as usize);
    if last <= start {
        return json!({"first": null, "blips": 0});
    }
    let mrow = |j: usize| m.row((j as i64 - offset) as usize);
    let equal: Vec<bool> = (start..last).map(|j| c.row(j) == mrow(j)).collect();
    let mut blips = Vec::new();
    let mut first = None;
    let mut k = 0;
    while k < equal.len() {
        if equal[k] {
            k += 1;
            continue;
        }
        let mut n = 0;
        while k + n < equal.len() && !equal[k + n] {
            n += 1;
        }
        if n >= BLIP || k + n >= equal.len() {
            first = Some(start + k);
            break;
        }
        blips.push(start as i64 + k as i64 - offset);
        k += n;
    }
    let Some(first) = first else {
        return json!({"first": null, "blips": blips.len(), "first_blip": blips.first()});
    };
    let diff = |j: usize| -> Vec<usize> {
        c.row(j)
            .iter()
            .zip(mrow(j))
            .enumerate()
            .filter(|(_, (a, b))| a != b)
            .map(|(i, _)| i)
            .collect()
    };
    let d0: HashSet<usize> = diff(first).into_iter().collect();
    let sample = |j: usize, cols: &[usize], history: bool| -> Vec<Value> {
        cols.iter()
            .take(12)
            .enumerate()
            .map(|(n, &k)| {
                let mut e = json!({"address": format!("{:#06x}", addrs[k]),
                    "cabemu": format!("{:02x}", c.row(j)[k]), "mame": format!("{:02x}", mrow(j)[k])});
                if history && n < 4 {
                    let mut h = serde_json::Map::new();
                    for (name, cabemu) in [("cabemu", true), ("mame", false)] {
                        let mut seen = Vec::new();
                        let mut prev = None;
                        for f in j.saturating_sub(600).max(start)..=j {
                            let v = if cabemu { c.row(f)[k] } else { mrow(f)[k] };
                            if prev != Some(v) {
                                seen.push(format!("{}:{v:02x}", f as i64 - offset));
                                prev = Some(v);
                            }
                        }
                        let tail = seen.split_off(seen.len().saturating_sub(6));
                        h.insert(name.into(), json!(tail));
                    }
                    e["history"] = Value::Object(h);
                }
                e
            })
            .collect()
    };
    let mut first_cols: Vec<usize> = d0.iter().copied().collect();
    first_cols.sort_unstable();
    let spread = (first..last).find_map(|j| {
        let new: Vec<usize> = diff(j).into_iter().filter(|k| !d0.contains(k)).collect();
        (!new.is_empty()).then(|| {
            json!({"first": j, "mame_frame": j as i64 - offset, "bytes": diff(j).len(), "sample": sample(j, &new, false)})
        })
    });
    json!({
        "first": first,
        "mame_frame": first as i64 - offset,
        "bytes": first_cols.len(),
        "sample": sample(first, &first_cols, true),
        "spread": spread,
        "blips": blips.len(),
        "first_blip": blips.first(),
    })
}

/// One character a frame: "=" equal at the same frame, "<"/">" MAME's one frame earlier or
/// later, "{"/"}" two, "." none; and "c" where MAME's RAM changed since the frame before.
pub fn pattern(c: &Rows, m: &Rows, n: usize) -> Value {
    let marks = [(0i64, '='), (-1, '<'), (1, '>'), (-2, '{'), (2, '}')];
    let mut eq = String::new();
    let mut chg = String::new();
    for j in 0..n.min(c.len()).min(m.len()) {
        let mark = marks.iter().find(|(d, _)| {
            let i = j as i64 + d;
            i >= 0 && (i as usize) < m.len() && c.row(j) == m.row(i as usize)
        });
        eq.push(mark.map_or('.', |(_, ch)| *ch));
        chg.push(if j > 0 && m.row(j) != m.row(j - 1) { 'c' } else { ' ' });
    }
    json!({"match": eq, "mame_changed": chg})
}

/// When never in step: the frame where the most bytes agree, and what differs there.
pub fn closest(c: &Rows, m: &Rows, until: usize, addrs: &[u32]) -> Value {
    let hi = c.len().min(m.len()).min(until);
    let Some(j) =
        (30..hi).max_by_key(|&j| c.row(j).iter().zip(m.row(j)).filter(|(a, b)| a == b).count())
    else {
        return Value::Null;
    };
    let diffs: Vec<usize> = c
        .row(j)
        .iter()
        .zip(m.row(j))
        .enumerate()
        .filter(|(_, (a, b))| a != b)
        .map(|(i, _)| i)
        .collect();
    json!({
        "frame": j,
        "equal": ((1.0 - diffs.len() as f64 / c.width.max(1) as f64) * 1000.0).round() / 1000.0,
        "bytes": diffs.len(),
        "sample": diffs.iter().take(12).map(|&k| json!({"address": format!("{:#06x}", addrs[k]),
            "cabemu": format!("{:02x}", c.row(j)[k]), "mame": format!("{:02x}", m.row(j)[k])})).collect::<Vec<_>>(),
    })
}

/// The addresses `mask.tsv` leaves out for `game`.
pub fn mask(game: &str) -> HashSet<u32> {
    let mut out = HashSet::new();
    for line in include_str!("mask.tsv").lines() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let mut f = line.split('\t');
        if f.next() != Some(game) {
            continue;
        }
        for part in f.next().unwrap_or("").split(',') {
            let (lo, hi) = part.trim().split_once('-').unwrap_or((part.trim(), part.trim()));
            if let (Ok(lo), Ok(hi)) = (u32::from_str_radix(lo, 16), u32::from_str_radix(hi, 16)) {
                out.extend(lo..=hi);
            }
        }
    }
    out
}

/// The address of byte `pos` of MAME's RAM rows.
pub fn address_of(ranges: &[(u32, u32)], pos: usize) -> u32 {
    let mut off = 0usize;
    for (s, e) in ranges {
        let n = (e - s + 1) as usize;
        if pos < off + n {
            return s + (pos - off) as u32;
        }
        off += n;
    }
    u32::MAX
}
