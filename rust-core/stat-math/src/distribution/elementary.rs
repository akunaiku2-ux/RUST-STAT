//! Distributions with closed-form tails, and the normal family.

use std::f64::consts::PI;

use super::{Continuous, ParameterError, Tail, finite, positive};
use crate::random::RandomBits;
use crate::special::{Tails, ln_normal_pdf, normal_quantile, normal_sf};

const REAL_LINE: (f64, f64) = (f64::NEG_INFINITY, f64::INFINITY);
const POSITIVE: (f64, f64) = (0.0, f64::INFINITY);

/// Applies `x = location + scale * z`, where `z` belongs to the upper tail and the distribution is
/// symmetric.
fn mirrored(tail: Tail, location: f64, scale: f64, upper_z: f64) -> f64 {
    match tail {
        Tail::Lower => location - scale * upper_z,
        Tail::Upper => location + scale * upper_z,
    }
}

/// Normal distribution.
///
/// ```
/// use stat_math::distribution::{Continuous, Normal};
/// let iq = Normal::new(100.0, 15.0).unwrap();
/// assert!((iq.sf(130.0) - 0.022750131948179207).abs() < 1e-16);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Normal {
    mean: f64,
    sd: f64,
}

impl Normal {
    /// Creates the normal distribution with the given mean and positive standard deviation.
    pub fn new(mean: f64, sd: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            mean: finite("mean", mean)?,
            sd: positive("standard deviation", sd)?,
        })
    }

    /// The standard normal distribution: mean 0 and standard deviation 1.
    pub fn standard() -> Self {
        Self { mean: 0.0, sd: 1.0 }
    }
}

impl Continuous for Normal {
    fn support(&self) -> (f64, f64) {
        REAL_LINE
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        ln_normal_pdf((x - self.mean) / self.sd) - libm::log(self.sd)
    }

    fn tails(&self, x: f64) -> Tails {
        let z = (x - self.mean) / self.sd;
        Tails {
            lower: normal_sf(-z),
            upper: normal_sf(z),
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        mirrored(tail, self.mean, self.sd, -normal_quantile(p))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.mean + self.sd * random.normal()
    }
}

/// Distribution of `exp(Z)`, where `Z` is normal with the given mean and standard deviation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LogNormal(Normal);

impl LogNormal {
    /// Creates the log-normal distribution from the mean and positive standard deviation of its logarithm.
    pub fn new(log_mean: f64, log_sd: f64) -> Result<Self, ParameterError> {
        Normal::new(log_mean, log_sd).map(Self)
    }
}

impl Continuous for LogNormal {
    fn support(&self) -> (f64, f64) {
        POSITIVE
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x <= 0.0 {
            return f64::NEG_INFINITY;
        }
        let ln_x = libm::log(x);
        self.0.ln_pdf(ln_x) - ln_x
    }

    fn tails(&self, x: f64) -> Tails {
        self.0.tails(if x <= 0.0 {
            f64::NEG_INFINITY
        } else {
            libm::log(x)
        })
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        libm::exp(self.0.tail_quantile(tail, p))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        libm::exp(self.0.sample(random))
    }
}

/// Logistic distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Logistic {
    location: f64,
    scale: f64,
}

impl Logistic {
    /// Creates the logistic distribution with the given location and positive scale.
    pub fn new(location: f64, scale: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            location: finite("location", location)?,
            scale: positive("scale", scale)?,
        })
    }
}

impl Continuous for Logistic {
    fn support(&self) -> (f64, f64) {
        REAL_LINE
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        let z = ((x - self.location) / self.scale).abs();
        -z - 2.0 * libm::log1p(libm::exp(-z)) - libm::log(self.scale)
    }

    fn tails(&self, x: f64) -> Tails {
        let z = (x - self.location) / self.scale;
        Tails {
            lower: 1.0 / (1.0 + libm::exp(-z)),
            upper: 1.0 / (1.0 + libm::exp(z)),
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        let odds_against = if p > 0.25 {
            libm::log1p((1.0 - 2.0 * p) / p)
        } else {
            libm::log1p(-p) - libm::log(p)
        };
        mirrored(tail, self.location, self.scale, odds_against)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.quantile(random.uniform())
    }
}

/// Cauchy distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cauchy {
    location: f64,
    scale: f64,
}

impl Cauchy {
    /// Creates the Cauchy distribution with the given location and positive scale.
    pub fn new(location: f64, scale: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            location: finite("location", location)?,
            scale: positive("scale", scale)?,
        })
    }
}

impl Continuous for Cauchy {
    fn support(&self) -> (f64, f64) {
        REAL_LINE
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        let z = (x - self.location) / self.scale;
        -libm::log(PI * self.scale) - 2.0 * libm::log(libm::hypot(1.0, z))
    }

    fn tails(&self, x: f64) -> Tails {
        // The angle of the point (z, 1) keeps full relative accuracy in both tails.
        let z = (x - self.location) / self.scale;
        Tails {
            lower: libm::atan2(1.0, -z) / PI,
            upper: libm::atan2(1.0, z) / PI,
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        let z = if p > 0.25 {
            libm::tan(PI * (0.5 - p))
        } else {
            1.0 / libm::tan(PI * p)
        };
        mirrored(tail, self.location, self.scale, z)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.quantile(random.uniform())
    }
}

/// Weibull distribution with `P(X > x) = exp(-(x / scale)^shape)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weibull {
    shape: f64,
    scale: f64,
}

impl Weibull {
    /// Creates the Weibull distribution with positive shape and scale.
    pub fn new(shape: f64, scale: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            shape: positive("shape", shape)?,
            scale: positive("scale", scale)?,
        })
    }
}

impl Continuous for Weibull {
    fn support(&self) -> (f64, f64) {
        POSITIVE
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x < 0.0 {
            return f64::NEG_INFINITY;
        }
        let ln_factor = libm::log(self.shape) - libm::log(self.scale);
        if x == 0.0 {
            return super::ln_density_at_end(self.shape, ln_factor);
        }
        let z = x / self.scale;
        ln_factor + (self.shape - 1.0) * libm::log(z) - libm::pow(z, self.shape)
    }

    fn tails(&self, x: f64) -> Tails {
        let hazard = libm::pow(x.max(0.0) / self.scale, self.shape);
        Tails {
            lower: -libm::expm1(-hazard),
            upper: libm::exp(-hazard),
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        let hazard = match tail {
            Tail::Lower => -libm::log1p(-p),
            Tail::Upper => -libm::log(p),
        };
        self.scale * libm::pow(hazard, 1.0 / self.shape)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        self.scale * libm::pow(random.exponential(), 1.0 / self.shape)
    }
}
