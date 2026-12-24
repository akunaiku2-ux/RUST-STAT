//! Standardised differences of means and their intervals from the noncentral t distribution.

use stat_math::distribution::{Continuous, NoncentralT};
use stat_math::root::find_root;
use stat_math::special::ln_beta;

use super::means::{Approximation, Group, pooled_variance, unequal};

/// A standardised difference with its confidence limits.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Effect {
    /// The standard deviation that divides the difference.
    pub unit: f64,
    pub value: f64,
    pub lower: f64,
    pub upper: f64,
}

/// The factor of Hedges (1981) that removes the bias of a standardised difference,
/// `Gamma(df / 2) / (sqrt(df / 2) Gamma((df - 1) / 2))`; `NaN` unless `df > 1`.
pub fn correction(df: f64) -> f64 {
    if df > 1.0 {
        // The ratio of the two gamma functions is `sqrt(pi) / B((df - 1) / 2, 1 / 2)`.
        let half = 0.5 * df;
        (std::f64::consts::PI / half).sqrt() * libm::exp(-ln_beta(half - 0.5, 0.5))
    } else {
        f64::NAN
    }
}

/// The noncentrality parameters for which the observed `t` lies at the upper and at the lower
/// `alpha / 2` point. `NaN` when `t` or `df` is not usable.
pub fn noncentrality(t: f64, df: f64, alpha: f64) -> (f64, f64) {
    let tail = alpha / 2.0;
    let usable = t.is_finite() && df.is_finite() && df > 0.0 && tail > 0.0 && tail < 0.5;
    if !usable {
        return (f64::NAN, f64::NAN);
    }
    // The lower limit of `-t` is the negative upper limit of `t`.
    let lower = |t: f64| {
        let excess = |delta: f64| {
            NoncentralT::new(df, delta).map_or(f64::NAN, |law| law.sf(t) - tail)
        };
        let step = (1.0 + t * t / (2.0 * df)).sqrt();
        let mut reach = 2.0 * step;
        // `sf` rises with the noncentrality and is near one half at `delta = t`.
        let top = t + step;
        for _ in 0..60 {
            if excess(t - reach) < 0.0 {
                let floor = 1e-14 * step;
                return find_root(excess, t - reach, top, floor).unwrap_or(f64::NAN);
            }
            reach *= 2.0;
        }
        f64::NAN
    };
    (lower(t), -lower(-t))
}

/// The difference in standard deviations `unit`, where `value * scale` has a noncentral t
/// distribution with `df` degrees of freedom.
fn effect(difference: f64, unit: f64, scale: f64, df: f64, alpha: f64) -> Effect {
    let value = if unit > 0.0 {
        difference / unit
    } else {
        f64::NAN
    };
    let (lower, upper) = noncentrality(value * scale, df, alpha);
    Effect {
        unit,
        value,
        lower: lower / scale,
        upper: upper / scale,
    }
}

impl Effect {
    /// The value and its limits times the factor for bias. `df` belongs to the standard deviation.
    pub fn corrected(self, df: f64) -> Self {
        let factor = correction(df);
        Self {
            unit: self.unit / factor,
            value: self.value * factor,
            lower: self.lower * factor,
            upper: self.upper * factor,
        }
    }
}

/// The mean of one group, less `null`, in standard deviations of the group.
pub fn one_sample(group: Group, null: f64, alpha: f64) -> Effect {
    let (sd, df) = (group.variance.sqrt(), group.n - 1.0);
    effect(group.mean - null, sd, group.n.sqrt(), df, alpha)
}

/// Cohen's d with the pooled standard deviation. `df` is that of the interval: that of the pooled
/// test, or that of the test with unequal variances (Stata).
pub fn pooled(a: Group, b: Group, df: f64, alpha: f64) -> Effect {
    let unit = pooled_variance(a, b).sqrt();
    effect(a.mean - b.mean, unit, equal_scale(a, b), df, alpha)
}

fn equal_scale(a: Group, b: Group) -> f64 {
    (a.n / (a.n + b.n) * b.n).sqrt()
}

/// Cohen's d with the root of the average of the two variances, and the degrees of freedom of that
/// average for the correction.
///
/// The interval comes from the statistic of Welch, so that it contains zero exactly if the test
/// does not reject.
pub fn average(a: Group, b: Group, approximation: Approximation, alpha: f64) -> (Effect, f64) {
    let sum = a.variance + b.variance;
    let unit = (sum / 2.0).sqrt();
    let test = unequal(a, b, approximation);
    let (pa, pb) = (a.variance / sum, b.variance / sum);
    let df = 1.0 / (pa * pa / (a.n - 1.0) + pb * pb / (b.n - 1.0));
    let found = effect(a.mean - b.mean, unit, unit / test.se, test.df, alpha);
    (found, df)
}

/// Glass's delta: the difference `a - b` in standard deviations of `control`, which is `a` or `b`.
/// `equal` assumes the same variance in the other group for the interval.
pub fn glass(a: Group, b: Group, control: Group, other: Group, equal: bool, alpha: f64) -> Effect {
    let scale = if equal {
        equal_scale(a, b)
    } else {
        let ratio = other.variance / control.variance;
        1.0 / (1.0 / control.n + ratio / other.n).sqrt()
    };
    let unit = control.variance.sqrt();
    effect(a.mean - b.mean, unit, scale, control.n - 1.0, alpha)
}
