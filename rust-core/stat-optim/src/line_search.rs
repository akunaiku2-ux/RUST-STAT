//! Step length along a descent direction.

use crate::vector;

/// Sufficient decrease and curvature parameters of the Wolfe conditions.
const DECREASE: f64 = 1e-4;
const CURVATURE: f64 = 0.9;
/// Relative rounding error assumed in function values.
const NOISE: f64 = 1e-12;
const MAX_TRIALS: usize = 60;

/// A point with its function value and gradient.
#[derive(Debug, Clone)]
pub struct Point {
    pub x: Vec<f64>,
    pub value: f64,
    pub gradient: Vec<f64>,
}

impl Point {
    pub fn is_finite(&self) -> bool {
        self.value.is_finite() && vector::all_finite(&self.gradient)
    }
}

/// End of the bracket: step, value and slope.
#[derive(Clone, Copy)]
struct End {
    step: f64,
    value: f64,
    slope: f64,
}

/// Finds a point on `start + step * direction` that satisfies the Wolfe conditions, or the
/// approximate Wolfe conditions of Hager and Zhang (2005, doi:10.1137/030601880) where function
/// values differ by no more than rounding error.
///
/// The bracket is `(low, high)`: `low` always satisfies the decrease condition with a slope that is
/// still too negative, and `high` violates the decrease condition or is not finite.
pub fn search(
    evaluate: &mut impl FnMut(Vec<f64>) -> Point,
    start: &Point,
    direction: &[f64],
    first_step: f64,
) -> Option<Point> {
    let slope = vector::dot(&start.gradient, direction);
    let noise = NOISE * start.value.abs();
    let mut low = End {
        step: 0.0,
        value: start.value,
        slope,
    };
    // `None`: nothing too long seen yet. `Some(None)` cannot be interpolated.
    let mut high: Option<(f64, Option<End>)> = None;
    let mut step = first_step;
    for trial in 1..=MAX_TRIALS {
        let point = evaluate(vector::shifted(&start.x, step, direction));
        let end = End {
            step,
            value: point.value,
            slope: vector::dot(&point.gradient, direction),
        };
        let finite = point.is_finite() && end.slope.is_finite();
        let decreases = finite
            && (end.value <= start.value + DECREASE * step * slope
                || (end.value <= start.value + noise
                    && end.slope <= (2.0 * DECREASE - 1.0) * slope));
        if decreases && end.slope >= CURVATURE * slope {
            return Some(point);
        }
        if decreases {
            let previous = low;
            low = end;
            if high.is_none() {
                step = extrapolate(previous, low);
                if !step.is_finite() {
                    return None;
                }
                continue;
            }
        } else {
            high = Some((step, finite.then_some(end)));
        }
        let (limit, end) = high?;
        let width = limit - low.step;
        if width <= 2.0 * f64::EPSILON * limit {
            return None;
        }
        step = match end {
            // A step into a region without finite values is shortened strongly.
            None => low.step + 0.1 * width,
            Some(end) => {
                let guess = if trial % 4 == 0 {
                    None
                } else {
                    interpolate(low, end, 100.0 * noise)
                };
                guess
                    .unwrap_or(low.step + 0.5 * width)
                    .clamp(low.step + 0.1 * width, limit - 0.1 * width)
            }
        };
    }
    None
}

/// Next step beyond `low`, from the zero of the linearly extrapolated slope.
fn extrapolate(previous: End, low: End) -> f64 {
    let width = low.step - previous.step;
    let ahead = if previous.slope < low.slope {
        -low.slope * width / (low.slope - previous.slope)
    } else {
        4.0 * width
    };
    low.step + ahead.clamp(width, 10.0 * width)
}

/// Minimum of the cubic through both ends, or the zero of the secant of the slopes where the values
/// are too close to each other.
fn interpolate(low: End, high: End, resolution: f64) -> Option<f64> {
    let width = high.step - low.step;
    let guess = if (high.value - low.value).abs() <= resolution {
        if high.slope <= 0.0 {
            return None;
        }
        low.step + width * low.slope / (low.slope - high.slope)
    } else {
        let z = 3.0 * (low.value - high.value) / width + low.slope + high.slope;
        let discriminant = z * z - low.slope * high.slope;
        if discriminant < 0.0 {
            return None;
        }
        let root = discriminant.sqrt();
        high.step - width * (high.slope + root - z) / (high.slope - low.slope + 2.0 * root)
    };
    guess.is_finite().then_some(guess)
}
