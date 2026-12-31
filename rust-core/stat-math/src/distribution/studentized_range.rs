//! Studentized range distribution.

use super::gamma::sample_sd_ratio;
use super::noncentral::LnSampleSd;
use super::{Continuous, ParameterError, Tail, solve_positive};
use crate::quadrature::ln_integral;
use crate::random::RandomBits;
use crate::special::{Tails, ln_normal_pdf, ln_normal_sf};

/// Distribution of the range of `groups` independent normal values divided by an independent
/// estimate of their standard deviation with `df` degrees of freedom. `df` may be infinite.
///
/// ```
/// use stat_math::distribution::{Continuous, StudentizedRange};
/// // For two groups the range is sqrt(2) |T|, and P(|T| <= 1) = 1/2 for one degree of freedom.
/// let p = StudentizedRange::new(2, 1.0).unwrap().cdf(2.0_f64.sqrt());
/// assert!((p - 0.5).abs() < 1e-13);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudentizedRange {
    groups: u32,
    df: f64,
    sd: LnSampleSd,
}

impl StudentizedRange {
    /// Creates the studentized range distribution for `groups` (at least 2) samples with `df` degrees of freedom, positive.
    pub fn new(groups: u32, df: f64) -> Result<Self, ParameterError> {
        if groups < 2 {
            return Err(ParameterError {
                parameter: "number of groups",
                requirement: "at least 2",
            });
        }
        if df.is_nan() || df <= 0.0 {
            return Err(ParameterError {
                parameter: "degrees of freedom",
                requirement: "positive",
            });
        }
        Ok(Self {
            groups,
            df,
            sd: LnSampleSd::new(df),
        })
    }

    /// Averages a function of the range `w = q S` over the distribution of `S`.
    fn average(&self, q: f64, ln_g: impl Fn(f64, f64) -> f64) -> f64 {
        if self.df == f64::INFINITY {
            libm::exp(ln_g(q, 0.0))
        } else {
            libm::exp(self.sd.ln_expectation(|u| ln_g(q * libm::exp(u), u)))
        }
    }
}

impl Continuous for StudentizedRange {
    fn support(&self) -> (f64, f64) {
        (0.0, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        libm::log(self.pdf(x))
    }

    fn pdf(&self, x: f64) -> f64 {
        if x.is_nan() {
            return x;
        }
        if x < 0.0 || x == f64::INFINITY || (x == 0.0 && self.groups > 2) {
            return 0.0;
        }
        let groups = f64::from(self.groups);
        self.average(x, |w, u| u + ln_range_pdf(groups, w))
    }

    fn tails(&self, x: f64) -> Tails {
        if x.is_nan() {
            return Tails { lower: x, upper: x };
        }
        if x <= 0.0 {
            return Tails {
                lower: 0.0,
                upper: 1.0,
            };
        }
        if x == f64::INFINITY {
            return Tails {
                lower: 1.0,
                upper: 0.0,
            };
        }
        let groups = f64::from(self.groups);
        let lower = self.average(x, |w, _| ln_range_cdf(groups, w)).min(1.0);
        if lower <= 0.5 {
            return Tails {
                lower,
                upper: 1.0 - lower,
            };
        }
        let upper = self.average(x, |w, _| ln_range_sf(groups, w));
        Tails {
            lower: 1.0 - upper,
            upper,
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        solve_positive(tail, p, 3.0, |x| self.tails(x))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        let mut low = f64::INFINITY;
        let mut high = f64::NEG_INFINITY;
        for _ in 0..self.groups {
            let value = random.normal();
            low = low.min(value);
            high = high.max(value);
        }
        let sd = if self.df == f64::INFINITY {
            1.0
        } else {
            sample_sd_ratio(random, self.df)
        };
        (high - low) / sd
    }
}

/// Beyond this range only one of the `k (k - 1) / 2` pairs can be that far apart. The probability of a
/// second pair is smaller by a factor of about `k exp(-w^2 / 12)`, here `k` times 1e-58.
const FAR: f64 = 40.0;

/// `ln (Phi(m + w/2) - Phi(m - w/2))` for `w > 0`.
fn ln_interval(m: f64, w: f64) -> f64 {
    let m = m.abs();
    if w < 0.01 {
        // Taylor series around the centre: the even derivatives of the density are the density times
        // the Hermite polynomials He2, He4 and He6.
        let h = 0.25 * w * w;
        let s = m * m;
        let he2 = s - 1.0;
        let he4 = (s - 6.0) * s + 3.0;
        let he6 = ((s - 15.0) * s + 45.0) * s - 15.0;
        let series = h * (he2 / 6.0 + h * (he4 / 120.0 + h * he6 / 5040.0));
        return libm::log(w) + ln_normal_pdf(m) + libm::log1p(series);
    }
    let near = ln_normal_sf(m - 0.5 * w);
    let far = ln_normal_sf(m + 0.5 * w);
    near + libm::log(-libm::expm1(far - near))
}

/// Density of the range of `k` standard normal values, as an integral over the centre of the range.
fn ln_range_pdf(k: f64, w: f64) -> f64 {
    if w > FAR {
        return libm::log(k * (k - 1.0)) + ln_normal_pdf(w * std::f64::consts::FRAC_1_SQRT_2)
            - 0.5 * std::f64::consts::LN_2;
    }
    let ln_inner = |m: f64| {
        let outer = ln_normal_pdf(m - 0.5 * w) + ln_normal_pdf(m + 0.5 * w);
        if k == 2.0 {
            outer
        } else {
            outer + (k - 2.0) * ln_interval(m, w)
        }
    };
    libm::log(k * (k - 1.0)) + ln_integral(ln_inner, 0.0, 0.5)
}

/// `ln P(range <= w)`: the smallest value is at `m - w/2` and the others lie above it within `w`.
fn ln_range_cdf(k: f64, w: f64) -> f64 {
    if w == 0.0 {
        return f64::NEG_INFINITY;
    }
    if w > FAR {
        // For huge w the peak at m = w/2 is narrower than the spacing of f64 values there.
        return libm::log1p(-libm::exp(ln_range_sf(k, w)));
    }
    let ln_inner = |m: f64| ln_normal_pdf(m - 0.5 * w) + (k - 1.0) * ln_interval(m, w);
    libm::log(k) + ln_integral(ln_inner, 0.0, 0.5)
}

/// `ln P(range > w)`: the smallest value is `z`, the others lie above it but not all within `w`.
fn ln_range_sf(k: f64, w: f64) -> f64 {
    if w > FAR {
        return libm::log(k * (k - 1.0)) + ln_normal_sf(w * std::f64::consts::FRAC_1_SQRT_2);
    }
    let ln_inner = |z: f64| {
        let above = ln_normal_sf(z);
        let beyond = ln_normal_sf(z + w);
        // above^(k-1) - (above - beyond)^(k-1) as a positive product. For a tiny ratio of the two
        // it is (k - 1) times the ratio, which must not underflow before the product is formed.
        let ln_ratio = beyond - above;
        let ln_not_all_within = if ln_ratio < -60.0 {
            libm::log(k - 1.0) + ln_ratio
        } else {
            libm::log(-libm::expm1((k - 1.0) * libm::log1p(-libm::exp(ln_ratio))))
        };
        ln_normal_pdf(z) + (k - 1.0) * above + ln_not_all_within
    };
    libm::log(k) + ln_integral(ln_inner, -0.5 * w, 0.5)
}
