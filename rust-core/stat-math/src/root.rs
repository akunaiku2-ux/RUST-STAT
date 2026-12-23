//! Root finding for a function of one variable.

/// Root of `f` between `a` and `b` by Chandrupatla's method (1997,
/// doi:10.1016/s0965-9978(96)00051-8).
///
/// Inverse quadratic interpolation is used where it is safe, bisection otherwise. The result has a
/// relative error of about two units of `f64::EPSILON` plus the absolute error `floor`. Infinite
/// function values are allowed.
///
/// Returns `None` if `f(a)` and `f(b)` have the same sign or one of them is NaN.
///
/// ```
/// let root = stat_math::root::find_root(|x| x * x - 2.0, 0.0, 2.0, 0.0).unwrap();
/// assert!((root - 2.0_f64.sqrt()).abs() < 1e-15);
/// ```
pub fn find_root(mut f: impl FnMut(f64) -> f64, a: f64, b: f64, floor: f64) -> Option<f64> {
    let (mut a, mut b) = (a, b);
    let (mut fa, mut fb) = (f(a), f(b));
    if fa == 0.0 {
        return Some(a);
    }
    if fb == 0.0 {
        return Some(b);
    }
    if fa.is_nan() || fb.is_nan() || (fa > 0.0) == (fb > 0.0) {
        return None;
    }
    let mut t = 0.5;
    // Bisection alone needs about 1100 halvings for the widest possible interval.
    for _ in 0..2200 {
        let x = a + t * (b - a);
        let fx = f(x);
        let (c, fc) = if (fx > 0.0) == (fa > 0.0) {
            (a, fa)
        } else {
            let previous = (b, fb);
            (b, fb) = (a, fa);
            previous
        };
        (a, fa) = (x, fx);
        // The root lies between a and b; c is the previous end point.
        let best = if fa.abs() < fb.abs() { a } else { b };
        let tolerance = 2.0 * f64::EPSILON * best.abs() + floor;
        let step = tolerance / (b - a).abs();
        if step > 0.5 || fa == 0.0 {
            return Some(if fa == 0.0 { a } else { best });
        }
        let xi = (a - b) / (c - b);
        let phi = (fa - fb) / (fc - fb);
        t = if phi * phi < xi && (1.0 - phi) * (1.0 - phi) < 1.0 - xi {
            fa / (fb - fa) * (fc / (fb - fc))
                + (c - a) / (b - a) * (fa / (fc - fa)) * (fb / (fc - fb))
        } else {
            0.5
        };
        t = if t.is_nan() {
            0.5
        } else {
            t.max(step).min(1.0 - step)
        };
    }
    Some(a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_flat_and_steep_roots() {
        let cube = find_root(|x| (x - 1.0) * (x - 1.0) * (x - 1.0), -3.0, 4.5, 0.0).unwrap();
        assert!((cube - 1.0).abs() < 1e-5, "{cube}");
        let steep = find_root(|x| libm::exp(x) - 1e30, 0.0, 100.0, 0.0).unwrap();
        assert!(
            (steep - 30.0 * std::f64::consts::LN_10).abs() < 1e-13,
            "{steep}"
        );
    }

    #[test]
    fn accepts_infinite_values() {
        let root = find_root(libm::log, 0.0, 5.0, 0.0).unwrap();
        assert!((root - 1.0).abs() < 1e-15, "{root}");
    }

    #[test]
    fn rejects_an_interval_without_sign_change() {
        assert_eq!(find_root(|x| x * x + 1.0, -1.0, 1.0, 0.0), None);
        assert_eq!(find_root(|_| f64::NAN, -1.0, 1.0, 0.0), None);
    }
}
