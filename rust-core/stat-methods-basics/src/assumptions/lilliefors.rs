//! The distance of Kolmogorov and Smirnov from a normal distribution with estimated parameters.

use stat_contract::EngineError;
use stat_data::method::Monitor;
use stat_math::distribution::{Continuous, Normal};
use stat_math::random::RandomBits;
use stat_resample::{Streams, replicate};

use super::polynomial;
use crate::sample::Sample;

/// The fewest cases of the approximations.
pub const FEWEST: f64 = 5.0;

/// The largest p-value of the approximation; beyond it the polynomial exceeds 1.
pub const LARGEST: f64 = 0.9;

/// Abdi and Molin (2007), equations 11 and 12.
const SIZE: [f64; 3] = [0.37872256037043, 1.30748185078790, 0.08861783849346];
const TAIL: [f64; 11] = [
    -0.37782822932809,
    1.67819837908004,
    -3.02959249450445,
    2.80015798142101,
    -1.39874347510845,
    0.40466213484419,
    -0.06353440854207,
    0.00287462087623,
    0.00069650013110,
    -0.00011872227037,
    0.00000575586834,
];

/// The largest distance between the empirical distribution of a sample and a normal distribution.
pub fn distance(sample: &Sample, mean: f64, sd: f64) -> f64 {
    let normal = Normal::standard();
    let n = sample.n();
    let (mut before, mut largest) = (0.0_f64, 0.0_f64);
    for (value, weight) in sample.distinct() {
        let expected = normal.cdf((value - mean) / sd);
        let upto = before + weight;
        largest = largest
            .max(expected - before / n)
            .max((upto / n).min(1.0) - expected);
        before = upto;
    }
    largest
}

/// Dallal and Wilkinson (1986); valid up to .10.
pub fn dallal_wilkinson(distance: f64, n: f64) -> f64 {
    let (d, n) = if n > 100.0 {
        (distance * libm::pow(n / 100.0, 0.49), 100.0)
    } else {
        (distance, n)
    };
    let size = n + 2.78019;
    let exponent = -7.01256 * d * d * size + 2.99587 * d * size.sqrt() - 0.122119
        + 0.974598 / n.sqrt()
        + 1.67997 / n;
    libm::exp(exponent)
}

/// Abdi and Molin (2007); `NaN` above [`LARGEST`].
pub fn abdi_molin(distance: f64, n: f64) -> f64 {
    let [b0, b1, b2] = SIZE;
    let (rest, size) = (1.0 / (distance * distance) - b0, b1 + n);
    // The root of `b2 a^2 + (b1 + n) a = rest`, without cancellation.
    let a = 2.0 * rest / (size + (size * size + 4.0 * b2 * rest).sqrt());
    // The polynomial reaches .9 just before 5 and is of no use after that.
    let p = polynomial(&TAIL, a.min(5.0));
    if p > LARGEST { f64::NAN } else { p }
}

/// The approximate p-value, or `NaN` for fewer than five cases or if it is above [`LARGEST`].
pub fn approximate_p(distance: f64, n: f64) -> f64 {
    if n < FEWEST {
        return f64::NAN;
    }
    let small = dallal_wilkinson(distance, n);
    if small <= 0.1 {
        return small;
    }
    let p = abdi_molin(distance, n);
    if p.is_nan() { p } else { p.max(0.1) }
}

/// The p-value from the distances of random normal samples of `n` cases.
pub(crate) fn simulated_p(
    observed: f64,
    n: usize,
    draws: usize,
    streams: &Streams,
    monitor: &Monitor,
) -> Result<f64, EngineError> {
    let observe = |finished: usize| {
        if finished.is_multiple_of(1000) {
            monitor.progress((100 * finished / draws) as u8, "monte_carlo");
        }
        !monitor.is_cancelled()
    };
    let reached = replicate(draws, streams, &observe, |_, random| {
        let sample = Sample::new((0..n).map(|_| random.normal()).collect(), None);
        let moments = sample.moments();
        distance(&sample, moments.mean, moments.sd) >= observed
    });
    // The replicates themselves cannot fail, so an error means that the user has stopped them.
    let reached = reached.map_err(|_| EngineError::cancelled())?;
    let extreme = reached.into_iter().filter(|&reached| reached).count();
    Ok((extreme + 1) as f64 / (draws + 1) as f64)
}
