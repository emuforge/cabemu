//! The CV1000 blitter's colour arithmetic: one pass over a run of pixels for each mode.
//!
//! Follows MAME 0.289 `src/mame/cave/cv1k_v.h`, `cv1k_v_in.ipp` and `cv1k_v_pixel.ipp` (David
//! Haywood, Luca Elia and MetalliC, BSD-3-Clause). Pixels are ARGB1555 as in the board's video
//! RAM; bit 15 is set where a pixel is drawn. Products of two 5-bit levels (tints have 6 bits)
//! are divided by 31, rounded down, and limited to 31; sums are limited to 31.
//!
//! Each combination of modes is its own loop without a branch, written so that the compiler runs
//! it over several pixels at once.

/// How a run is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Blend {
    /// Pixels whose bit 15 is clear are left out.
    pub transparent: bool,
    /// Mixed with what is there.
    pub blended: bool,
    /// Source factor: alpha, source, destination, 1, and the same from 1.
    pub s_mode: u8,
    /// Destination factor, likewise.
    pub d_mode: u8,
    /// Source alpha (0 to 31).
    pub s_alpha: u8,
    /// Destination alpha (0 to 31).
    pub d_alpha: u8,
    /// What the source is multiplied by first: red, green, blue, 31 for 1 (games give 32).
    pub tint: [u8; 3],
}

/// A tint that changes nothing: 32 and not 31, as the games give it.
pub const NO_TINT: [u8; 3] = [0x20; 3];

/// `x * y / 31`, rounded down, for products up to 1,953.
#[inline(always)]
fn mul(x: u16, y: u16) -> u16 {
    ((u32::from(x.wrapping_mul(y)) * 2115) >> 16) as u16
}

#[inline(always)]
fn min31(v: u16) -> u16 {
    (v as i16).min(31) as u16
}

#[inline(always)]
fn factor<const MODE: u8>(alpha: u16, s: u16, d: u16, of: u16) -> u16 {
    match MODE {
        0 => mul(alpha, of),
        1 => mul(s, of),
        2 => mul(d, of),
        4 => mul(31 - alpha, of),
        5 => mul(31 - s, of),
        6 => mul(31 - d, of),
        _ => of,
    }
}

#[inline(always)]
fn level<const S: u8, const D: u8>(sa: u16, da: u16, s: u16, d: u16) -> u16 {
    min31(factor::<S>(sa, s, d, s) + factor::<D>(da, s, d, d))
}

#[inline(never)]
fn mix<const S: u8, const D: u8, const TRANS: bool, const TINT: bool>(
    dst: &mut [u16],
    src: &[u16],
    b: &Blend,
) {
    let (sa, da) = (u16::from(b.s_alpha & 31), u16::from(b.d_alpha & 31));
    let [tr, tg, tb] = b.tint.map(|v| u16::from(v & 0x3F));
    let tint = |v: u16, t: u16| if TINT { min31(mul(v, t)) } else { v };
    for (d, &p) in dst.iter_mut().zip(src) {
        let q = *d;
        let r = level::<S, D>(sa, da, tint(p >> 10 & 31, tr), q >> 10 & 31);
        let g = level::<S, D>(sa, da, tint(p >> 5 & 31, tg), q >> 5 & 31);
        let l = level::<S, D>(sa, da, tint(p & 31, tb), q & 31);
        let v = p & 0x8000 | r << 10 | g << 5 | l;
        *d = if TRANS && p & 0x8000 == 0 { q } else { v };
    }
}

/// One pass over a run.
pub type Mix = fn(&mut [u16], &[u16], &Blend);

macro_rules! row {
    ($t:expr, $n:expr, $s:expr) => {
        [
            mix::<$s, 0, $t, $n>,
            mix::<$s, 1, $t, $n>,
            mix::<$s, 2, $t, $n>,
            mix::<$s, 3, $t, $n>,
            mix::<$s, 4, $t, $n>,
            mix::<$s, 5, $t, $n>,
            mix::<$s, 6, $t, $n>,
            mix::<$s, 3, $t, $n>,
        ]
    };
}
macro_rules! table {
    ($t:expr, $n:expr) => {
        [
            row!($t, $n, 0),
            row!($t, $n, 1),
            row!($t, $n, 2),
            row!($t, $n, 3),
            row!($t, $n, 4),
            row!($t, $n, 5),
            row!($t, $n, 6),
            row!($t, $n, 3),
        ]
    };
}
/// By transparency and tint, source mode and destination mode.
static MIX: [[[Mix; 8]; 8]; 4] =
    [table!(false, false), table!(false, true), table!(true, false), table!(true, true)];

/// A copy, with the source multiplied by the tint.
#[inline(never)]
fn tinted<const TRANS: bool>(dst: &mut [u16], src: &[u16], b: &Blend) {
    let [tr, tg, tb] = b.tint.map(|v| u16::from(v & 0x3F));
    for (d, &p) in dst.iter_mut().zip(src) {
        let r = min31(mul(p >> 10 & 31, tr));
        let g = min31(mul(p >> 5 & 31, tg));
        let l = min31(mul(p & 31, tb));
        let v = p & 0x8000 | r << 10 | g << 5 | l;
        *d = if TRANS && p & 0x8000 == 0 { *d } else { v };
    }
}

/// A copy of the pixels that are drawn.
#[inline(never)]
fn opaque(dst: &mut [u16], src: &[u16], _: &Blend) {
    for (d, &p) in dst.iter_mut().zip(src) {
        *d = if p & 0x8000 == 0 { *d } else { p };
    }
}

#[inline(never)]
fn copy(dst: &mut [u16], src: &[u16], _: &Blend) {
    dst.copy_from_slice(src);
}

/// The pass that draws a run as `b` says: `dst`, as much source, and `b` again.
#[must_use]
pub fn pass(b: &Blend) -> Mix {
    let tint = b.tint != NO_TINT;
    if b.blended {
        let kind = usize::from(b.transparent) * 2 + usize::from(tint);
        return MIX[kind][usize::from(b.s_mode & 7)][usize::from(b.d_mode & 7)];
    }
    match (b.transparent, tint) {
        (false, false) => copy,
        (true, false) => opaque,
        (false, true) => tinted::<false>,
        (true, true) => tinted::<true>,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn products_are_divided_by_31_exactly() {
        for x in 0..32u16 {
            for y in 0..64u16 {
                assert_eq!(mul(x, y), x * y / 31);
            }
        }
    }

    /// One level by the definition, in plain integers.
    fn slow(b: &Blend, tint: u32, s: u32, d: u32) -> u32 {
        let s = (s * tint / 31).min(31);
        let f = |mode: u8, alpha: u8, of: u32| {
            let x = match mode & 3 {
                0 => u32::from(alpha),
                1 => s,
                2 => d,
                _ => return of,
            };
            (if mode & 4 != 0 { 31 - x } else { x }) * of / 31
        };
        if !b.blended {
            return s;
        }
        (f(b.s_mode, b.s_alpha, s) + f(b.d_mode, b.d_alpha, d)).min(31)
    }

    #[test]
    fn every_mode_gives_the_levels_of_its_definition() {
        let mut seed = 1u32;
        let mut next = || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            seed >> 16
        };
        for mode in 0..256u32 {
            let b = Blend {
                transparent: mode & 64 != 0,
                blended: mode < 192,
                s_mode: (mode & 7) as u8,
                d_mode: (mode >> 3 & 7) as u8,
                s_alpha: (next() & 31) as u8,
                d_alpha: (next() & 31) as u8,
                tint: if mode & 128 != 0 {
                    [next(), next(), next()].map(|v| (v & 63) as u8)
                } else {
                    NO_TINT
                },
            };
            let src: Vec<u16> = (0..61).map(|_| next() as u16).collect();
            let old: Vec<u16> = (0..61).map(|_| next() as u16).collect();
            let mut dst = old.clone();
            pass(&b)(&mut dst, &src, &b);
            for i in 0..61 {
                let (s, d) = (u32::from(src[i]), u32::from(old[i]));
                let mut v = s & 0x8000;
                for (k, sh) in [(0, 10), (1, 5), (2, 0)] {
                    let t = u32::from(b.tint[k]);
                    v |= slow(&b, t, s >> sh & 31, d >> sh & 31) << sh;
                }
                let want = if b.transparent && s & 0x8000 == 0 { d } else { v };
                assert_eq!(u32::from(dst[i]), want, "mode {mode} pixel {i}");
            }
        }
    }
}
