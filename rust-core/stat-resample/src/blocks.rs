use stat_math::summation;

use crate::error::ResampleError;

/// Block lengths that minimise the mean squared error of the variance of the sample mean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BlockLength {
    /// Mean length for [`crate::Scheme::StationaryBlocks`].
    pub stationary: f64,
    /// For [`crate::Scheme::CircularBlocks`] and [`crate::Scheme::MovingBlocks`], to be rounded.
    pub circular: f64,
}

/// Chooses the block length from the autocorrelations of a series (Politis and White 2004,
/// doi:10.1081/ETC-120028836, with the correction by Patton, Politis and White 2009,
/// doi:10.1080/07474930802459016).
pub fn block_length(series: &[f64]) -> Result<BlockLength, ResampleError> {
    let n = series.len();
    if n < 8 {
        return Err(ResampleError::TooFew(
            "the choice of a block length needs eight observations",
        ));
    }
    if series.iter().any(|value| !value.is_finite()) {
        return Err(ResampleError::Invalid(
            "the series contains a missing value",
        ));
    }
    let largest = series.iter().fold(0.0_f64, |max, x| max.max(x.abs()));
    let scaled: Vec<f64> = series
        .iter()
        .map(|x| x / largest.max(f64::MIN_POSITIVE))
        .collect();
    let mean = summation::sum(&scaled) / n as f64;
    let centred: Vec<f64> = scaled.iter().map(|x| x - mean).collect();
    let covariance = |lag: usize| {
        if lag < n {
            summation::dot(&centred[lag..], &centred[..n - lag]) / n as f64
        } else {
            0.0
        }
    };
    let variance = covariance(0);
    if variance <= 1e-28 {
        return Err(ResampleError::Degenerate("the series is constant"));
    }
    let size = n as f64;
    let digits = libm::log10(size);
    let run = (digits.ceil() as usize).max(5);
    let longest = size.sqrt().ceil() as usize + run;
    let limit = 2.0 * (digits / size).sqrt();
    let significant: Vec<bool> = (1..=longest + run)
        .map(|lag| (covariance(lag) / variance).abs() >= limit)
        .collect();
    // The last lag before `run` consecutive autocorrelations that are not significant.
    let last = (0..=longest).find(|&m| !significant[m..m + run].contains(&true));
    let window = last.map_or(longest, |m| (2 * m.max(1)).min(longest));

    let mut spectrum = variance;
    let mut slope = 0.0;
    for lag in 1..=window {
        let x = lag as f64 / window as f64;
        let weight = if x <= 0.5 { 1.0 } else { 2.0 * (1.0 - x) };
        let term = 2.0 * weight * covariance(lag);
        spectrum += term;
        slope += lag as f64 * term;
    }
    let cap = (3.0 * size.sqrt()).min(size / 3.0).ceil();
    Ok(optimal(slope, spectrum, size, cap))
}

/// `(2 G^2 / D)^(1/3) n^(1/3)` with `D = 2 g^2` or `4/3 g^2`.
fn optimal(slope: f64, spectrum: f64, n: f64, cap: f64) -> BlockLength {
    // An estimated spectrum of zero asks for the longest blocks.
    if spectrum == 0.0 {
        return BlockLength {
            stationary: cap,
            circular: cap,
        };
    }
    let ratio = (slope / spectrum).abs();
    let length = |factor: f64| libm::cbrt(factor * n * ratio * ratio).clamp(1.0, cap);
    BlockLength {
        stationary: length(1.0),
        circular: length(1.5),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Table 1 of the correction: first-order autoregressions with known spectrum.
    ///
    /// The circular lengths printed for the third and the last row, 2.31 and 10.23, contradict the
    /// formulas of the paper (2.305 and 10.286) and are left out; see `docs/literature/resampling.md`.
    #[test]
    fn known_processes_have_the_published_lengths() {
        for (rho, n, stationary, circular) in [
            (0.7, 200.0, 11.47, 13.12),
            (0.7, 800.0, 18.20, 20.83),
            (0.1, 200.0, 2.01, f64::NAN),
            (0.1, 800.0, 3.20, 3.66),
            (-0.4, 200.0, 5.66, 6.48),
            (-0.4, 800.0, 8.99, f64::NAN),
        ] {
            // Sums of rho^|k| and of |k| rho^|k| over all k.
            let rho: f64 = rho;
            let slope = 2.0 * rho / (1.0 - rho).powi(2);
            let spectrum = (1.0 + rho) / (1.0 - rho);
            let length = optimal(slope, spectrum, n, 1e9);
            assert!(
                (length.stationary - stationary).abs() < 0.0051,
                "{length:?}"
            );
            if !circular.is_nan() {
                assert!((length.circular - circular).abs() < 0.0051, "{length:?}");
            }
        }
    }
}
