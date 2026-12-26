//! Deterministic cubic-bezier evaluation for the accepted Nalar curves.

/// A cubic-bezier easing curve with endpoints `(0, 0)` and `(1, 1)`.
///
/// The x coordinates must be in `[0, 1]`; y coordinates may overshoot for a future amended token.
/// Evaluation solves x(u) = t with a fixed iteration count, then evaluates y(u). No wall clock,
/// random source, or platform animation API is involved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CubicBezier {
    x1: f64,
    y1: f64,
    x2: f64,
    y2: f64,
}

impl CubicBezier {
    pub const fn new(x1: f64, y1: f64, x2: f64, y2: f64) -> Self {
        Self { x1, y1, x2, y2 }
    }

    pub const fn control_points(self) -> (f64, f64, f64, f64) {
        (self.x1, self.y1, self.x2, self.y2)
    }

    pub fn is_valid(self) -> bool {
        [self.x1, self.y1, self.x2, self.y2]
            .into_iter()
            .all(f64::is_finite)
            && (0.0..=1.0).contains(&self.x1)
            && (0.0..=1.0).contains(&self.x2)
    }

    /// Evaluate normalized progress. Inputs outside `[0, 1]` are clamped; endpoints are exact.
    pub fn evaluate(self, t: f64) -> f64 {
        if !t.is_finite() || t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        debug_assert!(self.is_valid());

        // Bisection is deterministic and avoids a platform-dependent Newton stopping point.
        // Forty iterations are ample for f64 precision on the bounded x interval.
        let mut low = 0.0;
        let mut high = 1.0;
        for _ in 0..40 {
            let u = (low + high) * 0.5;
            if self.axis(u, self.x1, self.x2) < t {
                low = u;
            } else {
                high = u;
            }
        }
        let u = (low + high) * 0.5;
        self.axis(u, self.y1, self.y2)
    }

    fn axis(self, u: f64, first: f64, second: f64) -> f64 {
        let inverse = 1.0 - u;
        3.0 * inverse * inverse * u * first + 3.0 * inverse * u * u * second + u * u * u
    }
}

pub const DECELERATE_MIN: CubicBezier = CubicBezier::new(0.33, 0.0, 0.1, 1.0);
pub const DECELERATE_MID: CubicBezier = CubicBezier::new(0.0, 0.0, 0.0, 1.0);
pub const ACCELERATE_MIN: CubicBezier = CubicBezier::new(0.8, 0.0, 0.78, 1.0);
pub const EASY_EASE: CubicBezier = CubicBezier::new(0.33, 0.0, 0.67, 1.0);
pub const LINEAR: CubicBezier = CubicBezier::new(0.0, 0.0, 1.0, 1.0);

#[cfg(test)]
mod tests {
    use super::*;

    fn close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "actual={actual}, expected={expected}"
        );
    }

    #[test]
    fn endpoints_and_clamping_are_exact() {
        for curve in [DECELERATE_MIN, DECELERATE_MID, ACCELERATE_MIN, EASY_EASE] {
            assert!(curve.is_valid());
            assert_eq!(curve.evaluate(0.0), 0.0);
            assert_eq!(curve.evaluate(1.0), 1.0);
            assert_eq!(curve.evaluate(-1.0), 0.0);
            assert_eq!(curve.evaluate(2.0), 1.0);
            assert_eq!(curve.evaluate(f64::NAN), 0.0);
        }
    }

    #[test]
    fn linear_curve_is_linear() {
        for step in 0..=20 {
            let t = f64::from(step) / 20.0;
            close(LINEAR.evaluate(t), t);
        }
    }

    #[test]
    fn easy_ease_is_symmetric() {
        for step in 0..=20 {
            let t = f64::from(step) / 20.0;
            close(EASY_EASE.evaluate(t) + EASY_EASE.evaluate(1.0 - t), 1.0);
        }
        close(EASY_EASE.evaluate(0.5), 0.5);
    }

    #[test]
    fn accepted_curves_are_monotonic() {
        for curve in [DECELERATE_MIN, DECELERATE_MID, ACCELERATE_MIN, EASY_EASE] {
            let mut previous = 0.0;
            for step in 1..=100 {
                let value = curve.evaluate(f64::from(step) / 100.0);
                assert!(value >= previous, "curve moved backwards at step {step}");
                previous = value;
            }
        }
    }
}
