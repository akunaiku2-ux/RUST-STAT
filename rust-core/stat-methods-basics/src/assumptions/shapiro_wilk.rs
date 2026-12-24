//! The test of Shapiro and Wilk after algorithm AS R94 of Royston (1995).

use stat_math::distribution::{Continuous, Normal};
use stat_math::summation::{dot, sum};

use super::polynomial;

/// The sample sizes for which the p-value has been validated.
pub const CASES: std::ops::RangeInclusive<usize> = 3..=5000;

/// Corrections of the two largest weights, in powers of `1 / sqrt(n)`.
const LAST: [f64; 6] = [0.0, 0.221157, -0.147981, -2.07119, 4.434685, -2.706056];
const SECOND_LAST: [f64; 6] = [0.0, 0.042981, -0.293762, -1.752461, 5.682633, -3.582633];

/// Mean and logarithm of the standard deviation of the transformed `1 - W`: in powers of `n` up to
/// 11 cases, in powers of `ln n` from 12 cases.
const SMALL_MEAN: [f64; 4] = [0.5440, -0.39978, 0.025054, -0.0006714];
const SMALL_LN_SD: [f64; 4] = [1.3822, -0.77857, 0.062767, -0.0020322];
const LARGE_MEAN: [f64; 4] = [-1.5861, -0.31082, -0.083751, 0.0038915];
const LARGE_LN_SD: [f64; 3] = [-0.4803, -0.082676, 0.0030302];

/// What equal values do to the weights.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Ties {
    /// Nothing, as in AS R94.
    Ignored,
    /// They share the score of their mean rank, as in Stata. The result can change when all values
    /// change their sign.
    Averaged,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ShapiroWilk {
    pub w: f64,
    /// `1 - W` relative to its median for normal data; `NaN` for three cases.
    pub v: f64,
    /// Normal score of the p-value; `NaN` for three cases, for which p is exact.
    pub z: f64,
    pub p: f64,
}

/// The test for values in ascending order.
///
/// `None` if there are too few or too many cases, if they are all equal, or if averaging the ranks
/// of ties leaves no valid weights.
pub fn shapiro_wilk(sorted: &[f64], ties: Ties) -> Option<ShapiroWilk> {
    let n = sorted.len();
    if !CASES.contains(&n) || sorted[0] == sorted[n - 1] {
        return None;
    }
    let weights = weights(sorted, ties)?;
    // Differences from a central value in units of the range lose no digits.
    let (centre, range) = (sorted[n / 2], sorted[n - 1] - sorted[0]);
    let mut x: Vec<f64> = sorted.iter().map(|x| (x - centre) / range).collect();
    let mut a = weights;
    for values in [&mut x, &mut a] {
        let mean = sum(values) / n as f64;
        for value in values.iter_mut() {
            *value -= mean;
        }
    }
    let product = dot(&a, &x).abs();
    let squares = dot(&a, &a) * dot(&x, &x);
    let w = (product / squares * product).min(1.0);
    // Without cancellation where W is close to 1.
    let rest = ((squares.sqrt() - product) * (squares.sqrt() + product) / squares).max(0.0);
    let cases = n as f64;
    if n == 3 {
        // `(6 / pi)(asin(sqrt(W)) - pi / 3)`, from `1 - W` because the arcsine is steep near 1.
        let p = 1.0 - 6.0 / std::f64::consts::PI * libm::asin(rest.sqrt());
        return Some(ShapiroWilk {
            w,
            v: f64::NAN,
            z: f64::NAN,
            p: p.clamp(0.0, 1.0),
        });
    }
    let (y, mean, ln_sd, median) = if n <= 11 {
        let gamma = 0.459 * cases - 2.273;
        let mean = polynomial(&SMALL_MEAN, cases);
        (
            -libm::log(gamma - libm::log(rest)),
            mean,
            polynomial(&SMALL_LN_SD, cases),
            libm::exp(gamma - libm::exp(-mean)),
        )
    } else {
        let size = libm::log(cases);
        let mean = polynomial(&LARGE_MEAN, size);
        (
            libm::log(rest),
            mean,
            polynomial(&LARGE_LN_SD, size),
            libm::exp(mean),
        )
    };
    let z = (y - mean) / libm::exp(ln_sd);
    Some(ShapiroWilk {
        w,
        v: rest / median,
        z,
        p: if z == f64::NEG_INFINITY {
            1.0
        } else {
            Normal::standard().sf(z)
        },
    })
}

/// The weights of the ordered values.
fn weights(sorted: &[f64], ties: Ties) -> Option<Vec<f64>> {
    let n = sorted.len();
    if n == 3 {
        let end = std::f64::consts::FRAC_1_SQRT_2;
        return Some(vec![-end, 0.0, end]);
    }
    let normal = Normal::standard();
    let score = |rank: f64| normal.quantile((rank - 0.375) / (n as f64 + 0.25));
    let mut a = Vec::with_capacity(n);
    match ties {
        Ties::Ignored => a.extend((1..=n).map(|rank| score(rank as f64))),
        Ties::Averaged => {
            for equal in sorted.chunk_by(|x, y| x == y) {
                let mean_rank = a.len() as f64 + (equal.len() + 1) as f64 / 2.0;
                a.resize(a.len() + equal.len(), score(mean_rank));
            }
        }
    }
    let total = dot(&a, &a);
    let u = 1.0 / (n as f64).sqrt();
    let corrected = |m: f64, coefficients: &[f64]| m / total.sqrt() + polynomial(coefficients, u);
    let mut ends = vec![(a[n - 1], corrected(a[n - 1], &LAST))];
    if n > 5 {
        ends.push((a[n - 2], corrected(a[n - 2], &SECOND_LAST)));
    }
    let left = |share: f64, part: fn(&(f64, f64)) -> f64| {
        ends.iter()
            .fold(share, |left, end| left - 2.0 * part(end) * part(end))
    };
    let (scores, squares) = (left(total, |end| end.0), left(1.0, |end| end.1));
    if scores <= 0.0 || squares <= 0.0 {
        return None;
    }
    let scale = (scores / squares).sqrt();
    for a in &mut a {
        *a /= scale;
    }
    for (index, (_, weight)) in ends.into_iter().enumerate() {
        a[index] = -weight;
        a[n - 1 - index] = weight;
    }
    Some(a)
}
