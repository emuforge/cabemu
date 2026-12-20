//! Exponentials with the same result on every host.

/// `e` to the power `x`, to about 1 part in 1e9.
#[inline(always)]
pub fn exp(x: f64) -> f64 {
    const LOG2_E: f64 = std::f64::consts::LOG2_E;
    const LN_2: f64 = std::f64::consts::LN_2;
    let x = x.clamp(-600.0, 600.0);
    // Adding 1.5 * 2^52 rounds to a whole number.
    const ROUND: f64 = 6_755_399_441_055_744.0;
    let whole = x * LOG2_E + ROUND;
    let n = whole - ROUND;
    let r = x - n * LN_2;
    let p = 1.0
        + r * (1.0
            + r * (0.5
                + r * (1.0 / 6.0
                    + r * (1.0 / 24.0
                        + r * (1.0 / 120.0 + r * (1.0 / 720.0 + r * (1.0 / 5040.0)))))));
    // The whole number is also in the lowest bits.
    p * f64::from_bits(whole.to_bits().wrapping_add(1023) << 52)
}

/// The hyperbolic tangent, and its slope.
#[inline(always)]
pub fn tanh(x: f64) -> (f64, f64) {
    let e = exp(2.0 * x.clamp(-20.0, 20.0));
    let t = (e - 1.0) / (e + 1.0);
    (t, 1.0 - t * t)
}

/// Solves `a x = b` in place for every column of `b` (`n` rows of `m`), by elimination.
pub fn solve(a: &mut [f64], b: &mut [f64], n: usize, m: usize) {
    for k in 0..n {
        let best = (k..n).max_by(|&i, &j| a[i * n + k].abs().total_cmp(&a[j * n + k].abs()));
        let best = best.unwrap_or(k);
        if best != k {
            for j in 0..n {
                a.swap(k * n + j, best * n + j);
            }
            for j in 0..m {
                b.swap(k * m + j, best * m + j);
            }
        }
        let pivot = a[k * n + k];
        let over = if pivot.abs() < 1e-300 { 0.0 } else { 1.0 / pivot };
        for i in 0..n {
            if i == k {
                continue;
            }
            let f = a[i * n + k] * over;
            if f != 0.0 {
                for j in k..n {
                    a[i * n + j] -= f * a[k * n + j];
                }
                for j in 0..m {
                    b[i * m + j] -= f * b[k * m + j];
                }
            }
        }
        for j in k..n {
            a[k * n + j] *= over;
        }
        for j in 0..m {
            b[k * m + j] *= over;
        }
    }
}

/// Solves `a x = b` in place for one column, when each row's own element is its greatest.
#[inline(always)]
pub fn quick<const N: usize>(a: &mut [[f64; N]; N], b: &mut [f64; N]) {
    match (a.as_flattened_mut(), &mut b[..]) {
        ([a], [b]) => *b /= *a,
        ([p, q, r, s], [x, y]) => {
            let over = 1.0 / (*p * *s - *q * *r);
            (*x, *y) = ((*x * *s - *y * *q) * over, (*y * *p - *x * *r) * over);
        }
        ([a, b, c, d, e, f, g, h, i], [x, y, z]) => {
            let (p, q, r) = (*e * *i - *f * *h, *f * *g - *d * *i, *d * *h - *e * *g);
            let over = 1.0 / (*a * p + *b * q + *c * r);
            (*x, *y, *z) = (
                (*x * p + *y * (*c * *h - *b * *i) + *z * (*b * *f - *c * *e)) * over,
                (*x * q + *y * (*a * *i - *c * *g) + *z * (*c * *d - *a * *f)) * over,
                (*x * r + *y * (*b * *g - *a * *h) + *z * (*a * *e - *b * *d)) * over,
            );
        }
        _ => {
            for k in 0..N {
                let row = a[k];
                let over = 1.0 / row[k];
                for i in k + 1..N {
                    let f = a[i][k] * over;
                    for j in k + 1..N {
                        a[i][j] -= f * row[j];
                    }
                    b[i] -= f * b[k];
                }
            }
            for k in (0..N).rev() {
                let mut sum = 0.0;
                for j in k + 1..N {
                    sum += a[k][j] * b[j];
                }
                b[k] = (b[k] - sum) / a[k][k];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exponentials_agree_with_the_real_ones() {
        for i in -400..=400 {
            let x = f64::from(i) * 0.1003;
            assert!((exp(x) / x.exp() - 1.0).abs() < 1e-7, "{x}");
            assert!((tanh(x).0 - x.tanh()).abs() < 1e-7, "{x}");
        }
    }

    #[test]
    fn both_ways_to_solve_agree() {
        fn agree<const N: usize>() {
            let at =
                |i: usize| if i.is_multiple_of(N + 1) { 9.0 } else { (i * 7 % 5) as f64 - 2.0 };
            let a: [[f64; N]; N] = std::array::from_fn(|x| std::array::from_fn(|y| at(x * N + y)));
            let b: [f64; N] = std::array::from_fn(|i| i as f64 - 1.5);
            let (mut x, mut y) = (b, b);
            solve(a.clone().as_flattened_mut(), &mut x, N, 1);
            quick(&mut a.clone(), &mut y);
            assert!(x.iter().zip(&y).all(|(x, y)| (x - y).abs() < 1e-12), "{x:?} {y:?}");
        }
        agree::<1>();
        agree::<2>();
        agree::<3>();
        agree::<4>();
        agree::<5>();
    }

    #[test]
    fn a_system_of_equations_is_solved() {
        let mut a = vec![0.0, 2.0, 1.0, 1.0, 0.0, 3.0, 4.0, 1.0, 0.0];
        let mut b = vec![7.0, 10.0, 6.0];
        solve(&mut a, &mut b, 3, 1);
        assert!(b.iter().zip([1.0, 2.0, 3.0]).all(|(x, y)| (x - y).abs() < 1e-12), "{b:?}");
    }
}
