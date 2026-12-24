//! Student's and Welch's tests for means, from the size, mean and variance of each group.

use stat_math::distribution::{Continuous, StudentT};

/// A group of cases. The size may have a fraction when cases are weighted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Group {
    pub n: f64,
    pub mean: f64,
    /// `NaN` for a group of one case.
    pub variance: f64,
}

/// The alternative hypothesis about a mean or a difference of means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alternative {
    TwoSided,
    Less,
    Greater,
}

/// Approximate degrees of freedom for unequal variances.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Approximation {
    /// Divides by `n - 1`; most programs call this the test of Welch.
    Satterthwaite,
    /// Divides by `n + 1` and subtracts 2 (Welch 1947; option `welch` of Stata).
    Welch,
}

/// A mean or a difference of means with its standard error.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contrast {
    pub difference: f64,
    /// Zero without variation; `NaN` with too few cases.
    pub se: f64,
    pub df: f64,
}

/// The mean of one group.
pub fn one(group: Group) -> Contrast {
    Contrast {
        difference: group.mean,
        se: (group.variance / group.n).sqrt(),
        df: group.n - 1.0,
    }
}

/// The variance within two groups that is common to both. A group of one case has no variation but
/// counts for the difference.
pub fn pooled_variance(a: Group, b: Group) -> f64 {
    let df = a.n + b.n - 2.0;
    let squares = |group: Group| {
        if group.n > 1.0 {
            (group.n - 1.0) * group.variance
        } else {
            0.0
        }
    };
    if df > 0.0 {
        (squares(a) + squares(b)) / df
    } else {
        f64::NAN
    }
}

/// The difference `a - b` with one variance for both groups.
pub fn pooled(a: Group, b: Group) -> Contrast {
    Contrast {
        difference: a.mean - b.mean,
        se: (pooled_variance(a, b) * (1.0 / a.n + 1.0 / b.n)).sqrt(),
        df: a.n + b.n - 2.0,
    }
}

/// The difference `a - b` when each group has its own variance.
pub fn unequal(a: Group, b: Group, approximation: Approximation) -> Contrast {
    let (va, vb) = (a.variance / a.n, b.variance / b.n);
    let total = va + vb;
    // In shares of the sum, so that no square leaves the range of numbers.
    let (sa, sb) = (va / total, vb / total);
    let df = match approximation {
        Approximation::Satterthwaite => {
            1.0 / (sa * sa / (a.n - 1.0) + sb * sb / (b.n - 1.0))
        }
        Approximation::Welch => 1.0 / (sa * sa / (a.n + 1.0) + sb * sb / (b.n + 1.0)) - 2.0,
    };
    Contrast {
        difference: a.mean - b.mean,
        se: total.sqrt(),
        df,
    }
}

impl Contrast {
    fn law(&self) -> Option<StudentT> {
        StudentT::new(self.df).ok().filter(|_| self.se > 0.0)
    }

    /// The test statistic for the hypothesis that the difference is `null`; `NaN` without variation.
    pub fn t(&self, null: f64) -> f64 {
        if self.se > 0.0 {
            (self.difference - null) / self.se
        } else {
            f64::NAN
        }
    }

    pub fn p(&self, null: f64, alternative: Alternative) -> f64 {
        let t = self.t(null);
        self.law().map_or(f64::NAN, |law| match alternative {
            Alternative::TwoSided => (2.0 * law.sf(t.abs())).min(1.0),
            Alternative::Less => law.sf(-t),
            Alternative::Greater => law.sf(t),
        })
    }

    /// Confidence limits that agree with the test; a one-sided interval has one infinite limit.
    pub fn limits(&self, alternative: Alternative, alpha: f64) -> (f64, f64) {
        let Some(law) = self.law() else {
            return (f64::NAN, f64::NAN);
        };
        let reach = |tail: f64| law.upper_quantile(tail) * self.se;
        match alternative {
            Alternative::TwoSided => {
                let reach = reach(alpha / 2.0);
                (self.difference - reach, self.difference + reach)
            }
            Alternative::Less => (f64::NEG_INFINITY, self.difference + reach(alpha)),
            Alternative::Greater => (self.difference - reach(alpha), f64::INFINITY),
        }
    }
}
