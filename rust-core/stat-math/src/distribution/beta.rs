//! Beta, F and Student t distributions.

use super::gamma::sample_sd_ratio;
use super::{
    Continuous, ParameterError, Tail, ln_density_at_end, positive, solve_positive, solve_tail,
};
use crate::random::RandomBits;
use crate::special::{
    Tails, beta_tails, beta_tails_at, ln_1p_minus, ln_beta_weight, normal_quantile, stirling_error,
};

/// Beta distribution on `(0, 1)`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Beta {
    a: f64,
    b: f64,
}

impl Beta {
    /// Creates the beta distribution with shapes `a` and `b`, both positive.
    pub fn new(a: f64, b: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            a: positive("first shape", a)?,
            b: positive("second shape", b)?,
        })
    }
}

impl Continuous for Beta {
    fn support(&self) -> (f64, f64) {
        (0.0, 1.0)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        let (a, b) = (self.a, self.b);
        if x == 0.0 {
            ln_density_at_end(a, libm::log(b))
        } else if x == 1.0 {
            ln_density_at_end(b, libm::log(a))
        } else if (0.0..1.0).contains(&x) {
            let y = 1.0 - x;
            ln_beta_weight(a, b, x, y, a * y - b * x) - libm::log(x) - libm::log1p(-x)
        } else if x.is_nan() {
            f64::NAN
        } else {
            f64::NEG_INFINITY
        }
    }

    fn tails(&self, x: f64) -> Tails {
        if x.is_nan() {
            return Tails {
                lower: f64::NAN,
                upper: f64::NAN,
            };
        }
        let x = x.clamp(0.0, 1.0);
        beta_tails(self.a, self.b, x, 1.0 - x)
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        // In the coordinate ln(x / (1 - x)) both x and 1 - x are known accurately.
        let part = |u: f64| 1.0 / (1.0 + libm::exp(-u));
        let start = libm::log(self.a) - libm::log(self.b);
        part(solve_tail(tail, p, (start, 0.5), (-745.0, 745.0), |u| {
            beta_tails(self.a, self.b, part(u), part(-u))
        }))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        let ln_odds = random.ln_gamma_variate(self.a) - random.ln_gamma_variate(self.b);
        1.0 / (1.0 + libm::exp(-ln_odds))
    }
}

/// F distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FisherF {
    df1: f64,
    df2: f64,
}

/// The arguments `x`, `y = 1 - x` and `lambda = (df1 / 2) y - (df2 / 2) x` of the beta ratio.
pub(super) fn f_to_beta(df1: f64, df2: f64, f: f64) -> (f64, f64, f64) {
    let scaled = df1 * f;
    if scaled == f64::INFINITY {
        return (1.0, 0.0, -0.5 * df2);
    }
    let total = scaled + df2;
    (
        scaled / total,
        df2 / total,
        0.5 * df1 * (df2 / total) * (1.0 - f),
    )
}

impl FisherF {
    /// Creates Fisher's F distribution with numerator and denominator degrees of freedom, both positive.
    pub fn new(df1: f64, df2: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            df1: positive("numerator degrees of freedom", df1)?,
            df2: positive("denominator degrees of freedom", df2)?,
        })
    }
}

impl Continuous for FisherF {
    fn support(&self) -> (f64, f64) {
        (0.0, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        if x < 0.0 || x == f64::INFINITY {
            return f64::NEG_INFINITY;
        }
        if x == 0.0 {
            return ln_density_at_end(0.5 * self.df1, 0.0);
        }
        let (part, rest, lambda) = f_to_beta(self.df1, self.df2, x);
        ln_beta_weight(0.5 * self.df1, 0.5 * self.df2, part, rest, lambda) - libm::log(x)
    }

    fn tails(&self, x: f64) -> Tails {
        let (part, rest, lambda) = f_to_beta(self.df1, self.df2, x.max(0.0));
        beta_tails_at(0.5 * self.df1, 0.5 * self.df2, part, rest, lambda)
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        solve_positive(tail, p, 1.0, |x| self.tails(x))
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        let ratio =
            random.ln_gamma_variate(0.5 * self.df1) - random.ln_gamma_variate(0.5 * self.df2);
        libm::exp(ratio + libm::log(self.df2) - libm::log(self.df1))
    }
}

/// Student t distribution.
///
/// ```
/// use stat_math::distribution::{Continuous, StudentT};
/// let critical = StudentT::new(10.0).unwrap().upper_quantile(0.025);
/// assert!((critical - 2.228).abs() < 5e-4);
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StudentT {
    df: f64,
}

impl StudentT {
    /// Creates Student's t distribution with `df` degrees of freedom, positive.
    pub fn new(df: f64) -> Result<Self, ParameterError> {
        Ok(Self {
            df: positive("degrees of freedom", df)?,
        })
    }

    /// `P(T > |t|)`.
    fn outer_tail(&self, t: f64) -> f64 {
        let square = t * t;
        if square == f64::INFINITY {
            return 0.0;
        }
        let total = self.df + square;
        let lambda = 0.5 * self.df * ((square - 1.0) / total);
        let tails = beta_tails_at(0.5 * self.df, 0.5, self.df / total, square / total, lambda);
        0.5 * tails.lower
    }

    /// `P(|T| > |t|)`, the two-sided p-value.
    pub fn two_sided(&self, t: f64) -> f64 {
        2.0 * self.outer_tail(t)
    }
}

impl Continuous for StudentT {
    fn support(&self) -> (f64, f64) {
        (f64::NEG_INFINITY, f64::INFINITY)
    }

    fn ln_pdf(&self, x: f64) -> f64 {
        // Gamma(a + 1/2) / (Gamma(a) sqrt(2 a pi)) in terms of the errors of Stirling's formula.
        let a = 0.5 * self.df;
        let constant = a * ln_1p_minus(0.5 / a) + stirling_error(a + 0.5)
            - stirling_error(a)
            - 0.5 * libm::log(std::f64::consts::TAU);
        let square = x * x;
        let ln_growth = if square == f64::INFINITY {
            2.0 * libm::log(x.abs()) - libm::log(self.df)
        } else {
            libm::log1p(square / self.df)
        };
        constant - (a + 0.5) * ln_growth
    }

    fn tails(&self, x: f64) -> Tails {
        let outer = self.outer_tail(x);
        if x > 0.0 {
            Tails {
                lower: 1.0 - outer,
                upper: outer,
            }
        } else {
            Tails {
                lower: outer,
                upper: 1.0 - outer,
            }
        }
    }

    fn tail_quantile(&self, tail: Tail, p: f64) -> f64 {
        if p == 0.5 {
            return 0.0;
        }
        let distance = solve_positive(Tail::Upper, p, -normal_quantile(p), |t| {
            let outer = self.outer_tail(t);
            Tails {
                lower: 1.0 - outer,
                upper: outer,
            }
        });
        if tail == Tail::Lower {
            -distance
        } else {
            distance
        }
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> f64 {
        random.normal() / sample_sd_ratio(random, self.df)
    }
}
