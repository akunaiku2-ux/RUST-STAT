//! Gamma and chi-squared distributions.

use super::{Continuous, ParameterError, Tail, ln_density_at_end, positive, solve_positive};
use crate::random::RandomBits;
use crate::special::{Tails, gamma_tails, ln_gamma_weight};

/// Gamma distribution with mean `shape * scale`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gamma {
    shape: f64,
    scale: f64,
}

impl Gamma {
    /// Creates the gamma distribution with positive shape and scale.
    pub fn new(shape: f64, scale: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            shape: positive("shape", shape)?,
            scale: positive("scale", scale)?,
        })
    }
}

impl Continuous for Gamma {
    fn support(&self) -> (f64, f64) {
        (0.0, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x < 0.0 {
            return f64::NEG_INFINITY;
        }
        if x == 0.0 {
            return ln_density_at_end(self.shape, -libm::log(self.scale));
        }
        // The density is x^a e^-x / Gamma(a) / x for scale 1.
        ln_gamma_weight(self.shape, x / self.scale) + libm::log(self.shape) - libm::log(x)
    }

    fn tails(&self, x: f64) -> Tails {
        gamma_tails(self.shape, x.max(0.0) / self.scale)
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        self.scale * solve_positive(tail, p, self.shape, |x| gamma_tails(self.shape, x))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.scale * libm::exp(random.ln_gamma_variate(self.shape))
    }
}

/// Chi-squared distribution.
///
/// ```
/// use stat_math::distribution::{ChiSquared, Continuous};
/// // With two degrees of freedom the upper tail is exp(-x / 2).
/// let p = ChiSquared::new(2.0).unwrap().sf(3.0);
/// assert!((p - (-1.5_f64).exp()).abs() < 1e-15);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChiSquared(Gamma);

impl ChiSquared {
    /// Creates the chi-squared distribution with `df` degrees of freedom, positive.
    pub fn new(df: f64) -> Result<Self, ParameterError> {
        Ok(Self(Gamma {
            shape: 0.5 * positive("degrees of freedom", df)?,
            scale: 2.0,
        }))
    }
}

impl Continuous for ChiSquared {
    fn support(&self) -> (f64, f64) {
        self.0.support()
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        self.0.ln_pdf(x)
    }

    fn tails(&self, x: f64) -> Tails {
        self.0.tails(x)
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        self.0.tail_quantile(tail, p)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.0.sample(random)
    }
}

/// `sqrt(X / df)` for a chi-squared `X`: the ratio of a sample standard deviation to the true one.
pub(super) fn sample_sd_ratio(random: &mut (impl RandomBits + ?Sized), df: f64) -> f64 {
    libm::exp(0.5 * (random.ln_gamma_variate(0.5 * df) - libm::log(0.5 * df)))
}
