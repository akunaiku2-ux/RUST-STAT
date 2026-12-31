//! Adaptive integration of a function of one variable.
//!
//! Formulas and sources are in `docs/literature/optimisation.md`.

use std::fmt;

use crate::summation;

/// Positive nodes of the 21-point Kronrod rule in decreasing order, with their weights. Every second
/// node, starting with the second one, belongs to the 10-point Gauss rule as well.
const KRONROD: [(f64, f64); 10] = [
    (0.995_657_163_025_808_1, 0.011_694_638_867_371_874),
    (0.973_906_528_517_171_7, 0.032_558_162_307_964_73),
    (0.930_157_491_355_708_2, 0.054_755_896_574_351_996),
    (0.865_063_366_688_984_5, 0.075_039_674_810_919_95),
    (0.780_817_726_586_416_9, 0.093_125_454_583_697_6),
    (0.679_409_568_299_024_4, 0.109_387_158_802_297_64),
    (0.562_757_134_668_604_7, 0.123_491_976_262_065_85),
    (0.433_395_394_129_247_2, 0.134_709_217_311_473_33),
    (0.294_392_862_701_460_2, 0.142_775_938_577_060_08),
    (0.148_874_338_981_631_22, 0.147_739_104_901_338_5),
];
const KRONROD_CENTRE: f64 = 0.149_445_554_002_916_9;
const GAUSS: [f64; 5] = [
    0.066_671_344_308_688_14,
    0.149_451_349_150_580_6,
    0.219_086_362_515_982_04,
    0.269_266_719_309_996_36,
    0.295_524_224_714_752_87,
];

const MAX_INTERVALS: usize = 2000;

#[derive(Debug, Clone, Copy, PartialEq)]
/// The outcome of a numerical integration.
pub struct Integral {
    /// The estimated integral.
    pub value: f64,
    /// Estimate of the absolute error, usually much larger than the error itself.
    pub error: f64,
    /// Number of integrand evaluations used.
    pub evaluations: usize,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum IntegrationError {
    /// A limit is NaN or a tolerance is negative or NaN.
    InvalidInput,
    /// The integrand is NaN or infinite at this point.
    NonFinite { at: f64 },
    /// The tolerance was not reached. The integral may diverge or the tolerance may be too strict.
    ToleranceNotReached(Integral),
}

impl fmt::Display for IntegrationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput => write!(f, "invalid integration limits or tolerances"),
            Self::NonFinite { at } => write!(f, "the integrand is not finite at {at}"),
            Self::ToleranceNotReached(best) => write!(
                f,
                "integration stopped at {} with an estimated error of {}",
                best.value, best.error
            ),
        }
    }
}

impl std::error::Error for IntegrationError {}

struct Piece {
    a: f64,
    b: f64,
    value: f64,
    error: f64,
}

/// Integral of `f` from `a` to `b`. Either limit may be infinite, and `a` may exceed `b`.
///
/// The interval with the largest estimated error is halved until the total error estimate is at most
/// `max(absolute, relative * |integral|)`. The end points themselves are never evaluated, so an
/// integrable singularity is allowed there. Shift it to 0 if possible, where the numbers are dense. A singularity or jump inside the range should be made an
/// end point by splitting the integral.
///
/// ```
/// use stat_math::integrate::integrate;
///
/// let normal = integrate(|x| libm::exp(-0.5 * x * x), f64::NEG_INFINITY, f64::INFINITY, 0.0, 1e-12);
/// assert!((normal.unwrap().value - std::f64::consts::TAU.sqrt()).abs() < 1e-13);
/// ```
pub fn integrate(
    mut f: impl FnMut(f64) -> f64,
    a: f64,
    b: f64,
    absolute: f64,
    relative: f64,
) -> Result<Integral, IntegrationError> {
    if a.is_nan() || b.is_nan() || !(absolute >= 0.0 && relative >= 0.0) {
        return Err(IntegrationError::InvalidInput);
    }
    if a == b {
        return Ok(Integral {
            value: 0.0,
            error: 0.0,
            evaluations: 0,
        });
    }
    if a > b {
        let mirrored = integrate(f, b, a, absolute, relative);
        return with_integral(mirrored, |integral| integral.value = -integral.value);
    }
    let mut evaluations = 0;
    let mut check = |x: f64| {
        evaluations += 1;
        let y = f(x);
        if y.is_finite() {
            Ok(y)
        } else {
            Err(IntegrationError::NonFinite { at: x })
        }
    };
    // An infinite range becomes 0 < t < 1 with x = a + (1 - t) / t.
    let result = if a.is_finite() && b.is_finite() {
        adapt(check, a, b, absolute, relative)
    } else {
        let mapped = |t: f64| {
            let x = (1.0 - t) / t;
            let y = if a.is_finite() {
                check(a + x)?
            } else if b.is_finite() {
                check(b - x)?
            } else {
                check(x)? + check(-x)?
            };
            // Dividing twice avoids the overflow of 1 / t^2.
            Ok(y / t / t)
        };
        adapt(mapped, 0.0, 1.0, absolute, relative)
    };
    with_integral(result, |integral| integral.evaluations = evaluations)
}

/// Changes the integral, whether or not the tolerance was reached.
fn with_integral(
    mut result: Result<Integral, IntegrationError>,
    change: impl FnOnce(&mut Integral),
) -> Result<Integral, IntegrationError> {
    if let Ok(integral) | Err(IntegrationError::ToleranceNotReached(integral)) = &mut result {
        change(integral);
    }
    result
}

/// Integrates over a finite range. The caller counts the evaluations.
fn adapt(
    mut f: impl FnMut(f64) -> Result<f64, IntegrationError>,
    a: f64,
    b: f64,
    absolute: f64,
    relative: f64,
) -> Result<Integral, IntegrationError> {
    let mut pieces = vec![rule(&mut f, a, b)?];
    loop {
        let values: Vec<f64> = pieces.iter().map(|piece| piece.value).collect();
        let result = Integral {
            value: summation::sum(&values),
            error: pieces.iter().map(|piece| piece.error).sum(),
            evaluations: 0,
        };
        if result.error <= absolute.max(relative * result.value.abs()) {
            return Ok(result);
        }
        let mut worst = 0;
        for (i, piece) in pieces.iter().enumerate() {
            if piece.error > pieces[worst].error {
                worst = i;
            }
        }
        let Piece { a, b, .. } = pieces[worst];
        let middle = 0.5 * a + 0.5 * b;
        // The outermost nodes of the halves must still differ from their end points.
        let too_narrow = b - a <= 1e3 * f64::EPSILON * a.abs().max(b.abs());
        if pieces.len() >= MAX_INTERVALS || too_narrow {
            return Err(IntegrationError::ToleranceNotReached(result));
        }
        pieces[worst] = rule(&mut f, a, middle)?;
        pieces.push(rule(&mut f, middle, b)?);
    }
}

/// 21-point Kronrod rule on one interval, with the error estimate of QUADPACK.
fn rule(
    f: &mut impl FnMut(f64) -> Result<f64, IntegrationError>,
    a: f64,
    b: f64,
) -> Result<Piece, IntegrationError> {
    let (centre, half) = (0.5 * a + 0.5 * b, 0.5 * b - 0.5 * a);
    let middle = f(centre)?;
    let mut kronrod = KRONROD_CENTRE * middle;
    let mut gauss = 0.0;
    let mut magnitude = kronrod.abs();
    let mut values = [(0.0, 0.0); KRONROD.len()];
    for (i, &(node, weight)) in KRONROD.iter().enumerate() {
        let (left, right) = (f(centre - half * node)?, f(centre + half * node)?);
        values[i] = (left, right);
        kronrod += weight * (left + right);
        magnitude += weight * (left.abs() + right.abs());
        if i % 2 == 1 {
            gauss += GAUSS[i / 2] * (left + right);
        }
    }
    // Integral of the distance from the mean: how much the integrand varies.
    let mean = 0.5 * kronrod;
    let mut variation = KRONROD_CENTRE * (middle - mean).abs();
    for (&(_, weight), (left, right)) in KRONROD.iter().zip(values) {
        variation += weight * ((left - mean).abs() + (right - mean).abs());
    }
    let difference = (kronrod - gauss).abs();
    let mut error = difference;
    if variation > 0.0 && difference > 0.0 {
        let ratio = 200.0 * difference / variation;
        error = variation * (ratio * ratio.sqrt()).min(1.0);
    }
    // Rounding makes a smaller estimate meaningless.
    error = error.max(2.0 * f64::EPSILON * magnitude);
    Ok(Piece {
        a,
        b,
        value: kronrod * half,
        error: error * half,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_are_exact_for_polynomials() {
        let sum = |degree: i32, gauss: bool| {
            let centre = if gauss { 0.0 } else { KRONROD_CENTRE };
            let mut sum = if degree == 0 { centre } else { 0.0 };
            for (i, (node, weight)) in KRONROD.iter().enumerate() {
                let weight = match (gauss, i % 2) {
                    (true, 0) => 0.0,
                    (true, _) => GAUSS[i / 2],
                    (false, _) => *weight,
                };
                sum += 2.0 * weight * node.powi(degree);
            }
            sum
        };
        for degree in (0..=30).step_by(2) {
            let exact = 2.0 / f64::from(degree + 1);
            assert!((sum(degree, false) - exact).abs() < 1e-15, "{degree}");
            if degree <= 18 {
                assert!((sum(degree, true) - exact).abs() < 1e-15, "{degree}");
            }
        }
    }
}
