use std::f64::consts::PI;

use crate::error::ModelError;

/// Weight of the covariance between observations at some distance in time.
///
/// All of them guarantee a covariance matrix without negative variances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kernel {
    /// Falls linearly to zero (Newey and West 1987, doi:10.2307/1913610).
    Bartlett,
    Parzen,
    /// Never exactly zero (Andrews 1991, doi:10.2307/2938229).
    QuadraticSpectral,
}

/// Settings of covariance estimators for autocorrelated errors.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hac {
    pub kernel: Kernel,
    /// Distance in time at which the Bartlett and Parzen weights reach zero.
    pub bandwidth: f64,
    /// Multiply by the small-sample factor.
    pub small_sample: bool,
}

impl Hac {
    /// Bartlett weights that include the given number of lags, with the small-sample factor.
    pub fn newey_west(lags: usize) -> Self {
        Self {
            kernel: Kernel::Bartlett,
            bandwidth: lags as f64 + 1.0,
            small_sample: true,
        }
    }

    /// The common rule `floor(4 (T / 100)^(2/9))` for the number of lags. It ignores the data and is
    /// often too small if the errors are strongly autocorrelated.
    ///
    /// ```
    /// assert_eq!(stat_model::Hac::rule_of_thumb(100), 4);
    /// ```
    pub fn rule_of_thumb(periods: usize) -> usize {
        libm::floor(4.0 * libm::pow(periods as f64 / 100.0, 2.0 / 9.0)) as usize
    }

    pub(crate) fn check(&self) -> Result<(), ModelError> {
        if self.bandwidth > 0.0 && self.bandwidth.is_finite() {
            Ok(())
        } else {
            Err(ModelError::InvalidBandwidth)
        }
    }

    /// Weight at a positive distance.
    pub(crate) fn weight(&self, distance: f64) -> f64 {
        let x = distance / self.bandwidth;
        match self.kernel {
            Kernel::Bartlett => (1.0 - x).max(0.0),
            Kernel::Parzen if x <= 0.5 => 1.0 - 6.0 * x * x * (1.0 - x),
            Kernel::Parzen => {
                let rest = (1.0 - x).max(0.0);
                2.0 * rest * rest * rest
            }
            Kernel::QuadraticSpectral => {
                let z = 1.2 * PI * x;
                if z < 0.05 {
                    // The closed form loses digits here.
                    let square = z * z;
                    1.0 - square / 10.0 * (1.0 - square / 28.0 * (1.0 - square / 54.0))
                } else {
                    3.0 / (z * z) * (libm::sin(z) / z - libm::cos(z))
                }
            }
        }
    }

    /// Whether all weights from this distance on are zero.
    pub(crate) fn ends_before(&self, distance: f64) -> bool {
        self.kernel != Kernel::QuadraticSpectral && distance >= self.bandwidth
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_have_known_values() {
        let weight = |kernel, x| {
            Hac {
                kernel,
                bandwidth: 2.0,
                small_sample: false,
            }
            .weight(2.0 * x)
        };
        assert_eq!(weight(Kernel::Bartlett, 0.25), 0.75);
        assert_eq!(weight(Kernel::Bartlett, 1.5), 0.0);
        assert_eq!(weight(Kernel::Parzen, 0.5), 0.25);
        assert_eq!(weight(Kernel::Parzen, 0.75), 0.03125);
        assert_eq!(weight(Kernel::Parzen, 1.0), 0.0);
        // z = pi gives 3 / pi^2.
        let value = weight(Kernel::QuadraticSpectral, 1.0 / 1.2);
        assert!((value - 3.0 / (PI * PI)).abs() < 1e-15);
        // The series and the closed form agree where they meet.
        let at = 0.05 / (1.2 * PI);
        let (below, above) = (
            weight(Kernel::QuadraticSpectral, at * (1.0 - 1e-12)),
            weight(Kernel::QuadraticSpectral, at * (1.0 + 1e-12)),
        );
        assert!((below - above).abs() < 1e-12);
    }
}
