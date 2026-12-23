//! Integration of the smooth, single-peaked integrands that occur in distribution functions.

use std::sync::OnceLock;

const POINTS: usize = 32;

/// Nodes and weights of the Gauss-Legendre rule on `[-1, 1]` (DLMF 3.5(v)).
fn gauss_legendre() -> &'static [(f64, f64); POINTS] {
    static RULE: OnceLock<[(f64, f64); POINTS]> = OnceLock::new();
    RULE.get_or_init(|| {
        let n = POINTS as f64;
        std::array::from_fn(|i| {
            let mut x = libm::cos(std::f64::consts::PI * (i as f64 + 0.75) / (n + 0.5));
            let mut derivative = 0.0;
            // Newton's method doubles the number of correct digits; the start has at least three.
            for _ in 0..6 {
                let (mut previous, mut current) = (1.0, x);
                for k in 2..=POINTS {
                    let k = k as f64;
                    let next = ((2.0 * k - 1.0) * x * current - (k - 1.0) * previous) / k;
                    (previous, current) = (current, next);
                }
                derivative = n * (x * current - previous) / (x * x - 1.0);
                x -= current / derivative;
            }
            (x, 2.0 / ((1.0 - x * x) * derivative * derivative))
        })
    })
}

/// The integrand is dropped where it is below `exp(-NEGLIGIBLE)` times its maximum.
const NEGLIGIBLE: f64 = 40.0;

/// Integral of `exp(h(z))` over `0 < z < limit`, for a concave `h` with `h(0) = 0` whose maximum is
/// at or very near 0. `width` is a first guess of the point where `h` has fallen to -40.
pub(crate) fn decaying_tail(h: impl Fn(f64) -> f64, width: f64, limit: f64) -> f64 {
    const PANELS: u32 = 3;
    let mut width = width.min(limit);
    while width < limit && h(width) > -NEGLIGIBLE {
        width = (1.3 * width).min(limit);
    }
    let half = width / f64::from(2 * PANELS);
    let mut sum = 0.0;
    for panel in 0..PANELS {
        let centre = half * f64::from(2 * panel + 1);
        for &(x, weight) in gauss_legendre() {
            sum += weight * libm::exp(h(centre + half * x));
        }
    }
    sum * half
}

/// `ln` of the integral of `exp(ln_f(x))` over the real line, for a smooth single-peaked integrand.
///
/// The trapezoidal rule converges geometrically for analytic integrands that vanish at both ends
/// (Trefethen and Weideman 2014, doi:10.1137/130932132): halving the step squares the error.
/// `start` must have a finite `ln_f`, and `step` is the expected distance to the peak.
pub(crate) fn ln_integral(ln_f: impl Fn(f64) -> f64, start: f64, step: f64) -> f64 {
    let (peak, height, spread) = find_peak(&ln_f, start, step);
    if !height.is_finite() {
        return height;
    }
    let cut = height - NEGLIGIBLE - 2.0;
    let left = find_edge(&ln_f, peak, -spread, cut);
    let right = find_edge(&ln_f, peak, spread, cut);
    let value = |x: f64| libm::exp(ln_f(x) - height);

    let tolerance = 1e-9 + 16.0 * f64::EPSILON * height.abs();
    let mut intervals = 24_u32;
    let mut width = (right - left) / f64::from(intervals);
    let mut sum: f64 = (0..=intervals)
        .map(|i| value(left + f64::from(i) * width))
        .sum();
    let mut previous = sum * width;
    // The limit ends the refinement of an integrand that is not smooth. No caller reaches it.
    while intervals < 1 << 20 {
        sum += (0..intervals)
            .map(|i| value(left + (f64::from(i) + 0.5) * width))
            .sum::<f64>();
        width *= 0.5;
        intervals *= 2;
        let current = sum * width;
        // An error of 1e-9 before the last halving is far below rounding error after it. The
        // logarithm has a rounding error proportional to its size, which no refinement removes.
        if (current - previous).abs() <= tolerance * current {
            return height + libm::log(current);
        }
        previous = current;
    }
    height + libm::log(previous)
}

/// Position and height of the maximum, both approximate, and the width of the last bracket.
fn find_peak(f: &impl Fn(f64) -> f64, start: f64, step: f64) -> (f64, f64, f64) {
    let mut step = step;
    let (mut a, mut fa) = (start, f(start));
    let (mut b, mut fb) = (a + step, f(a + step));
    if fb < fa {
        ((a, fa), (b, fb)) = ((b, fb), (a, fa));
        step = -step;
    }
    // Move uphill with growing steps until the function falls again.
    let (c, fc) = loop {
        step *= 2.0;
        let c = b + step;
        let fc = f(c);
        if fc > fb && c.is_finite() {
            ((a, fa), (b, fb)) = ((b, fb), (c, fc));
        } else {
            break (c, fc);
        }
    };
    let ((mut low, mut f_low), (mut high, mut f_high)) = if a < c {
        ((a, fa), (c, fc))
    } else {
        ((c, fc), (a, fa))
    };
    // Golden section search until the integrand varies by less than a factor e across the bracket.
    let mut evaluations = 0;
    while fb - f_low.min(f_high) > 1.0 && evaluations < 300 {
        evaluations += 1;
        let x = if high - b > b - low {
            b + 0.381_966 * (high - b)
        } else {
            b - 0.381_966 * (b - low)
        };
        let fx = f(x);
        if fx > fb {
            if x > b {
                (low, f_low) = (b, fb);
            } else {
                (high, f_high) = (b, fb);
            }
            (b, fb) = (x, fx);
        } else if x > b {
            (high, f_high) = (x, fx);
        } else {
            (low, f_low) = (x, fx);
        }
    }
    // A peak narrower than the spacing of f64 values must not give an empty bracket, from which
    // `find_edge` could never move.
    (b, fb, (high - low).max(f64::EPSILON * (1.0 + b.abs())))
}

/// Point beyond which `f` stays below `cut`, searched from `peak` in the direction of `spread`.
fn find_edge(f: &impl Fn(f64) -> f64, peak: f64, spread: f64, cut: f64) -> f64 {
    let mut inside = 0.0;
    let mut outside = spread;
    while f(peak + outside) > cut && outside.is_finite() {
        inside = outside;
        outside *= 2.0;
    }
    for _ in 0..4 {
        let middle = 0.5 * (inside + outside);
        if f(peak + middle) > cut {
            inside = middle;
        } else {
            outside = middle;
        }
    }
    peak + outside
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gauss_rule_is_exact_for_polynomials_of_degree_63() {
        for degree in [0, 2, 30, 62] {
            let sum: f64 = gauss_legendre()
                .iter()
                .map(|&(x, w)| w * x.powi(degree))
                .sum();
            let exact = 2.0 / f64::from(degree + 1);
            assert!((sum / exact - 1.0).abs() < 1e-13, "degree {degree}: {sum}");
        }
    }

    #[test]
    fn integrates_a_shifted_normal_density() {
        for (mean, sd) in [(0.0, 1.0), (1.0, 1e-4), (-7.0, 50.0)] {
            let ln_f = |x: f64| -0.5 * ((x - mean) / sd) * ((x - mean) / sd);
            let expected = 0.5 * libm::log(std::f64::consts::TAU) + libm::log(sd);
            let result = ln_integral(ln_f, 0.0, 1.0);
            assert!((result - expected).abs() < 1e-13, "{mean} {sd}: {result}");
        }
    }

    #[test]
    fn integrates_an_asymmetric_integrand() {
        // The integral of exp(a x - e^x) is Gamma(a).
        for a in [0.05, 1.0, 30.0] {
            let result = ln_integral(|x| a * x - libm::exp(x), 0.0, 1.0);
            assert!((result - libm::lgamma(a)).abs() < 1e-13, "{a}: {result}");
        }
    }
}
