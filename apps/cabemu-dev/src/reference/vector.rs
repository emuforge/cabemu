//! Games on a vector screen: MAME's bitmap of such a screen is empty, so its snapshots are kept
//! instead, drawn at cabemu's size and shape, and the comparison looks for each picture's lines
//! in the other.

use std::collections::BTreeMap;
use std::path::Path;

use serde_json::{Value, json};

use super::mame::Frame;

/// Pictures past which a run keeps them at half size.
const MANY: usize = 24;

/// A game's vector screen.
#[derive(Clone, Debug)]
pub struct Screen {
    /// The picture's size, upright, at the size a run keeps.
    pub w: usize,
    pub h: usize,
    /// MAME's tag of the main CPU.
    cpu: &'static str,
    /// MAME's snapshot, and where cabemu's picture starts in it, when MAME shows more.
    snap: (usize, usize),
    at: (usize, usize),
}

/// The vector screen of the game in `zip`, for a run that keeps `pictures` pictures; `None` for
/// any other screen.
pub fn screen(zip: &Path, pictures: usize) -> Option<Screen> {
    let (set, _) = cabemu_core::identify_file(zip).ok()?;
    let cpu = include_str!("vector.tsv")
        .lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| l.split_once('\t'))
        .find(|(driver, _)| *driver == set.driver_id)?
        .1;
    let (w, h) = (set.screen.width as usize, set.screen.height as usize);
    let (w, h) = if set.screen.orientation.is_vertical() { (h, w) } else { (w, h) };
    let part = if pictures > MANY { 2 } else { 1 };
    let (w, h) = (w / part, h / part);
    let name = format!("set {}", set.canonical_parent());
    let cut: Option<Vec<usize>> = include_str!("vector.tsv")
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .find(|(n, _)| *n == name)
        .map(|(_, v)| v.split(' ').filter_map(|v| v.parse().ok()).collect());
    let (snap, at) = match cut.as_deref() {
        Some(&[x, y, uw, uh, of_w, of_h]) => {
            let near = |v: usize, pixels: usize, units: usize| (v * pixels + units / 2) / units;
            ((near(of_w, w, uw), near(of_h, h, uh)), (near(x, w, uw), near(y, h, uh)))
        }
        _ => ((w, h), (0, 0)),
    };
    Some(Screen { w, h, cpu, snap, at })
}

impl Screen {
    /// MAME's arguments for a snapshot of this size, with the game's coloured overlay.
    pub fn args(&self) -> [String; 4] {
        [
            "-snapsize".into(),
            format!("{}x{}", self.snap.0, self.snap.1),
            "-snapview".into(),
            "auto".into(),
        ]
    }

    /// `mame.lua` for this game: its snapshots as pictures, and its main CPU.
    pub fn script(&self, lua: &str) -> String {
        lua.replace(
            "local px, w, h = screen:pixels()",
            "local w, h = manager.machine.video:snapshot_size()\n  \
             local px = manager.machine.video:snapshot_pixels()",
        )
        // A snapshot is of the list as it is now, not of the frame before.
        .replace("\"<I4I2I2\", f - 1, w, h", "\"<I4I2I2\", f, w, h")
        .replace("tag:match(\":maincpu$\")", &format!("tag:match(\":{}$\")", self.cpu))
    }

    /// The part of MAME's snapshot that cabemu shows.
    pub fn cut(&self, f: Frame) -> Frame {
        if (f.w, f.h) != self.snap || self.snap == (self.w, self.h) {
            return f;
        }
        let (x, y) = self.at;
        let rows = (y..y + self.h).flat_map(|y| &f.rgb[(y * f.w + x) * 3..][..self.w * 3]);
        Frame { w: self.w, h: self.h, rgb: rows.copied().collect() }
    }

    /// cabemu's picture at this size.
    pub fn fit(&self, f: Frame) -> Frame {
        if f.w != self.w * 2 || f.h != self.h * 2 {
            return f;
        }
        let mut rgb = Vec::with_capacity(self.w * self.h * 3);
        for y in 0..self.h {
            for x in 0..self.w {
                for k in 0..3 {
                    let at = |dx: usize, dy: usize| {
                        u16::from(f.rgb[((y * 2 + dy) * f.w + x * 2 + dx) * 3 + k])
                    };
                    rgb.push(((at(0, 0) + at(1, 0) + at(0, 1) + at(1, 1)) / 4) as u8);
                }
            }
        }
        Frame { w: self.w, h: self.h, rgb }
    }
}

/// The Lua that gives the game in `zip` the same random numbers as cabemu, when `numbers.tsv`
/// lists it.
pub fn numbers(zip: &Path) -> Option<String> {
    let (set, _) = cabemu_core::identify_file(zip).ok()?;
    let line = include_str!("numbers.tsv")
        .lines()
        .find(|l| l.split('\t').next() == Some(set.canonical_parent()))?;
    let mut fields = line.split('\t').skip(1);
    let cpu = fields.next()?;
    let addresses: Vec<String> = fields.next()?.split(' ').map(|a| format!("0x{a}")).collect();
    let pokey = fields.next() == Some("pokey");
    let mut script = include_str!("numbers.lua")
        .replace("@CPU@", cpu)
        .replace("@ADDRESSES@", &addresses.join(", "))
        .replace("@POKEY@", if pokey { "true" } else { "false" });
    if set.driver_id == "atari_starwars" {
        script += include_str!("matrix.lua");
    }
    Some(script)
}

/// Light that has to be found in the other picture, of 255.
const LIT: u8 = 28;
/// How far from its place a line may be found, in pixels of a picture 540 high.
const REACH: usize = 1;

/// What one picture has that the other does not: pixels of light looked for, of which nothing is
/// near in the other, and of which what is near has another colour or is far brighter or darker.
#[derive(Clone, Copy, Debug, Default)]
struct Missing {
    lit: usize,
    gone: usize,
    off: usize,
}

fn missing(a: &Frame, b: &Frame) -> Missing {
    let mut n = Missing::default();
    let reach = (REACH * a.h.max(540) / 540) as i64;
    let peak = |p: &[u8]| p.iter().copied().max().unwrap_or(0);
    for y in 0..a.h {
        for x in 0..a.w {
            let p = &a.rgb[(y * a.w + x) * 3..][..3];
            let light = peak(p);
            if light < LIT {
                continue;
            }
            n.lit += 1;
            let (mut near, mut alike) = (false, false);
            'find: for dy in -reach..=reach {
                for dx in -reach..=reach {
                    let (qx, qy) = (x as i64 + dx, y as i64 + dy);
                    if qx < 0 || qy < 0 || qx >= b.w as i64 || qy >= b.h as i64 {
                        continue;
                    }
                    let q = &b.rgb[(qy as usize * b.w + qx as usize) * 3..][..3];
                    let other = peak(q);
                    if other < LIT / 3 {
                        continue;
                    }
                    near = true;
                    let (l, o) = (f32::from(light), f32::from(other));
                    if o >= l / 4.0
                        && p.iter()
                            .zip(q)
                            .all(|(c, d)| (f32::from(*c) / l - f32::from(*d) / o).abs() < 0.3)
                    {
                        alike = true;
                        break 'find;
                    }
                }
            }
            n.gone += usize::from(!near);
            n.off += usize::from(near && !alike);
        }
    }
    n
}

/// (share of the light that is missing from either picture, share that is there in another colour).
fn distance(c: &Frame, m: &Frame) -> (f64, f64) {
    if c.w != m.w || c.h != m.h {
        return (1.0, 0.0);
    }
    let (a, b) = (missing(c, m), missing(m, c));
    let all = (a.lit + b.lit).max(1) as f64;
    ((a.gone + b.gone) as f64 / all, (a.off + b.off) as f64 / all)
}

/// Up to this share of the light two pictures are the same: the ends and crossings of lines,
/// which each draws in its own way.
const SAME: f64 = 0.004;
/// Up to this share they are near: a small thing that moved.
const NEAR: f64 = 0.04;

/// Frames before MAME's that cabemu's pictures are looked at too: MAME shows a list when the next
/// one starts, cabemu when it ends.
pub const BEFORE: i64 = 3;

/// Compares each of MAME's pictures with the one most like it of cabemu's at the same frame and the
/// [`BEFORE`] frames before it (`cab`, by cabemu's frame, `offset` after MAME's).
/// Keeps up to six pairs as PNG in `out`, the worst of each part of the run.
pub fn compare(
    cab: &BTreeMap<i64, Frame>,
    offset: i64,
    mame: &BTreeMap<i64, Frame>,
    attract: i64,
    out: &Path,
) -> Value {
    let mut from = BTreeMap::new();
    let mut ahead = 0;
    let mut rows = Vec::new();
    for (f, m) in mame {
        let best = (0..=BEFORE)
            .filter_map(|back| Some((back, cab.get(&(f + offset - back))?)))
            .map(|(back, c)| (distance(c, m), back, c))
            .min_by(|a, b| (a.0.0 + a.0.1).total_cmp(&(b.0.0 + b.0.1)));
        if let Some(((gone, off), back, c)) = best {
            rows.push((*f, gone, off));
            from.insert(*f, c);
            ahead += back;
        }
    }
    if rows.is_empty() {
        return json!({"verdict": "CABEMU_FAILED"});
    }
    let ahead = (ahead as f64 / rows.len() as f64 * 100.0).round() / 100.0;
    let state = |r: &(i64, f64, f64)| {
        if r.1 + r.2 <= SAME {
            "same"
        } else if r.1 + r.2 <= NEAR {
            "near"
        } else if r.1 <= NEAR {
            "palette"
        } else {
            "different"
        }
    };
    let share = |pred: &dyn Fn(&(i64, f64, f64)) -> bool, part: &dyn Fn(i64) -> bool| {
        let of: Vec<_> = rows.iter().filter(|r| part(r.0)).collect();
        let n = of.iter().filter(|r| pred(r)).count();
        (n as f64 / of.len().max(1) as f64 * 1000.0).round() / 1000.0
    };
    let matches = |r: &(i64, f64, f64)| matches!(state(r), "same" | "near");
    let all = |_: i64| true;
    let dark = |f: &Frame| f.rgb.iter().all(|&v| v < LIT);
    let blank = rows.iter().filter(|r| dark(from[&r.0]) && !dark(&mame[&r.0])).count();
    let (same, strictly) = (share(&matches, &all), share(&|r| state(r) == "same", &all));
    let palette = share(&|r| state(r) == "palette", &all);
    let verdict = if blank >= rows.len().div_ceil(2) {
        "BLANK"
    } else if rows.iter().all(|r| r.1 + r.2 == 0.0) {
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
    // The worst picture of each sixth of the run.
    for part in rows.chunks(rows.len().div_ceil(6)) {
        let Some(worst) = part.iter().max_by(|a, b| (a.1 + a.2).total_cmp(&(b.1 + b.2))) else {
            continue;
        };
        let path = out.join(format!("cabemu_vs_mame_{:04}.png", worst.0));
        let _ = super::side_by_side(from[&worst.0], &mame[&worst.0], &path);
    }
    json!({
        "verdict": verdict,
        "how": "vector",
        "frames_ahead": ahead,
        "palette_off": palette > 0.2,
        "same": same,
        "strictly_same": strictly,
        "near": share(&|r| state(r) == "near", &all),
        "palette": palette,
        "attract_same": share(&matches, &|f| f < attract),
        "play_same": share(&matches, &|f| f >= attract),
        "first_divergence": rows.iter().find(|r| !matches(r)).map(|r| r.0),
        "checkpoints": rows.iter().map(|r| json!({"frame": r.0, "state": state(r),
            "pixels": (r.1 * 10000.0).round() / 10000.0,
            "palette": (r.2 * 10000.0).round() / 10000.0})).collect::<Vec<_>>(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(lines: &[(usize, [u8; 3])]) -> Frame {
        let (w, h) = (120, 540);
        let mut rgb = vec![0; w * h * 3];
        for &(y, colour) in lines {
            for x in 10..110 {
                rgb[(y * w + x) * 3..][..3].copy_from_slice(&colour);
            }
        }
        Frame { w, h, rgb }
    }

    #[test]
    fn a_line_moved_by_a_pixel_is_found_and_one_moved_by_more_is_not() {
        let white = [200; 3];
        let a = picture(&[(50, white), (90, white)]);
        assert_eq!(distance(&a, &picture(&[(51, white), (90, [90; 3])])), (0.0, 0.0));
        assert!(distance(&a, &picture(&[(54, white), (90, white)])).0 > 0.4);
        assert!(distance(&a, &picture(&[(50, white)])).0 > 0.3);
        let (gone, off) = distance(&a, &picture(&[(50, [200, 0, 0]), (90, white)]));
        assert!(gone == 0.0 && off > 0.4);
    }
}
