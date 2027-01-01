//! One-way analysis of variance, F tests and the proportion of variance that an effect explains.

use stat_math::distribution::{Continuous, FisherF, NoncentralF};
use stat_math::root::find_root;
use stat_math::summation::{dot, sum};

/// Values that differ by less than this many units of rounding count as equal.
const ROUNDING: f64 = 16.0 * f64::EPSILON;

/// An F test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Test {
    pub f: f64,
    pub df1: f64,
    pub df2: f64,
    pub p: f64,
}

impl Test {
    /// The p-value is `NaN` when the statistic or its degrees of freedom are not usable.
    pub fn new(f: f64, df1: f64, df2: f64) -> Self {
        let p = if f.is_finite() {
            FisherF::new(df1, df2).map_or(f64::NAN, |law| law.sf(f))
        } else {
            f64::NAN
        };
        Self { f, df1, df2, p }
    }
}

/// The variation between and within groups.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OneWay {
    /// Number of cases, or the sum of the weights.
    pub n: f64,
    pub between: f64,
    /// Zero when the values differ only by rounding.
    pub within: f64,
    pub df1: f64,
    pub df2: f64,
}

impl OneWay {
    /// `NaN` without variation within the groups or without degrees of freedom for it.
    pub fn test(&self) -> Test {
        let f = if self.within > 0.0 && self.df1 > 0.0 && self.df2 > 0.0 {
            (self.between / self.df1) / (self.within / self.df2)
        } else {
            f64::NAN
        };
        Test::new(f, self.df1, self.df2)
    }
}

/// The weighted mean, exact to rounding even if the values share many leading digits.
pub(super) fn mean(values: &[f64], weights: Option<&[f64]>) -> f64 {
    let Some(&origin) = values.first() else {
        return f64::NAN;
    };
    let shifted: Vec<f64> = values.iter().map(|x| x - origin).collect();
    origin
        + match weights {
            Some(weights) => dot(&shifted, weights) / sum(weights),
            None => sum(&shifted) / values.len() as f64,
        }
}

/// The largest sum of squares that rounding alone gives `n` values up to `largest`.
pub(super) fn rounding(n: f64, largest: f64) -> f64 {
    n * (ROUNDING * largest) * (ROUNDING * largest)
}

/// Splits the variation of the values of several groups. Each group has at least one value; weights
/// are frequencies.
pub fn one_way(groups: &[(&[f64], Option<&[f64]>)]) -> OneWay {
    let origin = groups
        .first()
        .map_or(f64::NAN, |(values, weights)| mean(values, *weights));
    let mut sizes = Vec::new();
    let mut means = Vec::new();
    let mut within = Vec::new();
    let mut largest = 0.0_f64;
    for (values, weights) in groups {
        // Differences from one origin keep all digits of the data.
        let shifted: Vec<f64> = values.iter().map(|x| x - origin).collect();
        let centre = mean(&shifted, *weights);
        let off: Vec<f64> = shifted.iter().map(|x| x - centre).collect();
        within.push(match weights {
            Some(weights) => {
                let weighted: Vec<f64> = off.iter().zip(*weights).map(|(x, w)| x * w).collect();
                dot(&off, &weighted)
            }
            None => dot(&off, &off),
        });
        sizes.push(weights.map_or(values.len() as f64, sum));
        means.push(centre);
        largest = values.iter().fold(largest, |most, x| most.max(x.abs()));
    }
    let n = sum(&sizes);
    let centre = mean(&means, Some(&sizes));
    let between: Vec<f64> = means
        .iter()
        .zip(&sizes)
        .map(|(mean, n)| n * (mean - centre) * (mean - centre))
        .collect();
    let within = sum(&within);
    OneWay {
        n,
        between: sum(&between),
        within: if within <= rounding(n, largest) {
            0.0
        } else {
            within
        },
        df1: groups.len() as f64 - 1.0,
        df2: n - groups.len() as f64,
    }
}

/// Welch's test (1951) for groups with size, mean and variance. `None` unless there are two groups
/// or more, each with more than one case and with variation.
pub fn welch(groups: &[(f64, f64, f64)]) -> Option<Test> {
    let usable = |&(n, _, variance): &(f64, f64, f64)| n > 1.0 && variance > 0.0;
    if groups.len() < 2 || !groups.iter().all(usable) {
        return None;
    }
    let k = groups.len() as f64;
    let precision: Vec<f64> = groups.iter().map(|(n, _, v)| n / v).collect();
    let means: Vec<f64> = groups.iter().map(|group| group.1).collect();
    let (total, centre) = (sum(&precision), mean(&means, Some(&precision)));
    let between: Vec<f64> = means
        .iter()
        .zip(&precision)
        .map(|(mean, w)| w * (mean - centre) * (mean - centre))
        .collect();
    let spread: Vec<f64> = groups
        .iter()
        .zip(&precision)
        .map(|((n, _, _), w)| (1.0 - w / total) * (1.0 - w / total) / (n - 1.0))
        .collect();
    let spread = sum(&spread);
    let f = sum(&between) / (k - 1.0) / (1.0 + 2.0 * (k - 2.0) * spread / (k * k - 1.0));
    Some(Test::new(f, k - 1.0, (k * k - 1.0) / (3.0 * spread)))
}

/// The noncentrality parameters for which the observed F lies at the upper and at the lower
/// `alpha / 2` point, or zero if no parameter is that small. `NaN` when the test is not usable.
pub fn noncentrality(test: &Test, alpha: f64) -> (f64, f64) {
    let tail = alpha / 2.0;
    if test.p.is_nan() || !(tail > 0.0 && tail < 0.5) {
        return (f64::NAN, f64::NAN);
    }
    let tails = |noncentrality: f64| {
        NoncentralF::new(test.df1, test.df2, noncentrality).map(|law| law.tails(test.f))
    };
    let above = |x: f64| tails(x).map_or(f64::NAN, |tails| tails.upper - tail);
    let below = |x: f64| tails(x).map_or(f64::NAN, |tails| tail - tails.lower);
    let limit = |excess: &dyn Fn(f64) -> f64| {
        if excess(0.0) >= 0.0 {
            return 0.0;
        }
        let mut reach = test.df1 * test.f + 10.0;
        for _ in 0..60 {
            if excess(reach) > 0.0 {
                return find_root(excess, 0.0, reach, 1e-14 * reach).unwrap_or(f64::NAN);
            }
            reach *= 2.0;
        }
        f64::NAN
    };
    (limit(&above), limit(&below))
}

/// How large an effect is, from its F test.
///
/// `size` links the noncentrality parameter to the proportion of variance. It is the number of
/// cases (Steiger 2004; Olejnik and Algina 2003). Some programs use `df1 + df2 + 1`, which is the
/// same in a one-way design.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Proportion {
    test: Test,
    size: f64,
}

impl Proportion {
    pub fn new(test: Test, size: f64) -> Self {
        Self { test, size }
    }

    /// The sum of squares of the effect as a part of itself and the error.
    pub fn eta(&self) -> f64 {
        let effect = self.test.df1 * self.test.f;
        effect / (effect + self.test.df2)
    }

    pub fn epsilon(&self) -> f64 {
        self.epsilon_of(self.eta())
    }

    pub fn omega(&self) -> f64 {
        self.omega_of(self.eta())
    }

    /// The value of epsilon squared that belongs to a value of eta squared.
    pub fn epsilon_of(&self, eta: f64) -> f64 {
        let Test { df1, df2, .. } = self.test;
        1.0 - (1.0 - eta) * (df1 + df2) / df2
    }

    /// The value of omega squared that belongs to a value of eta squared.
    pub fn omega_of(&self, eta: f64) -> f64 {
        let Test { df1, df2, .. } = self.test;
        // Both sides of the ratio are in units of the mean square of the error, times 1 - eta.
        let effect = eta * df2 - df1 * (1.0 - eta);
        effect / (effect + self.size * (1.0 - eta))
    }

    /// Confidence limits of the proportion of variance in the population.
    pub fn limits(&self, alpha: f64) -> (f64, f64) {
        let (lower, upper) = noncentrality(&self.test, alpha);
        (lower / (lower + self.size), upper / (upper + self.size))
    }
}

/// A planned contrast of group means against the pooled error of a one-way analysis.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Contrast {
    pub estimate: f64,
    pub se: f64,
    pub t: f64,
    pub ss: f64,
    pub f: f64,
    pub df: f64,
    pub p: f64,
}

/// The contrast `coefficients` of the group means of `groups` (size, mean), tested against
/// the pooled error with mean square `mse` on `df2` degrees of freedom. `None` when the
/// coefficients do not match the groups, do not sum to zero, or leave no error.
pub fn contrast(
    mse: f64,
    df2: f64,
    groups: &[(f64, f64)],
    coefficients: &[f64],
) -> Option<Contrast> {
    if groups.len() < 2
        || coefficients.len() != groups.len()
        || df2.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater)
    {
        return None;
    }
    let total: f64 = coefficients.iter().sum();
    let scale: f64 = coefficients.iter().map(|c| c.abs()).sum();
    if total.abs() > 1e-9 * scale.max(1.0) {
        return None;
    }
    let estimate: f64 = coefficients
        .iter()
        .zip(groups)
        .map(|(c, (_, mean))| c * mean)
        .sum();
    let denom: f64 = coefficients
        .iter()
        .zip(groups)
        .map(|(c, (n, _))| c * c / n)
        .sum();
    if denom.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
        return None;
    }
    let ss = estimate * estimate / denom;
    let (se, t, f, p) = if mse > 0.0 {
        let se = (mse * denom).sqrt();
        let f = ss / mse;
        (se, estimate / se, f, Test::new(f, 1.0, df2).p)
    } else {
        (f64::NAN, f64::NAN, f64::NAN, f64::NAN)
    };
    Some(Contrast {
        estimate,
        se,
        t,
        ss,
        f,
        df: df2,
        p,
    })
}

/// Orthonormal polynomial vectors for equally spaced levels at 0, 1, ..., k-1, degrees
/// 0..k-1, by Gram-Schmidt on the monomials. The sign makes the last entry positive
/// for degrees above zero.
pub fn gram_polynomials(k: usize) -> Vec<Vec<f64>> {
    let mut basis: Vec<Vec<f64>> = Vec::with_capacity(k);
    for degree in 0..k {
        let mut v: Vec<f64> = (0..k).map(|i| (i as f64).powi(degree as i32)).collect();
        for u in &basis {
            let coefficient: f64 = v.iter().zip(u).map(|(a, b)| a * b).sum();
            for (value, basis_value) in v.iter_mut().zip(u) {
                *value -= coefficient * basis_value;
            }
        }
        let norm: f64 = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if norm.partial_cmp(&0.0) != Some(std::cmp::Ordering::Greater) {
            continue;
        }
        for value in &mut v {
            *value /= norm;
        }
        if degree > 0 && v[k - 1] < 0.0 {
            for value in &mut v {
                *value = -*value;
            }
        }
        basis.push(v);
    }
    basis
}

/// Coefficient vectors of a planned-contrast kind for `k` groups: `custom` returns the
/// given vector as the only contrast, the named kinds return `k - 1` contrasts.
pub fn contrast_coefficients(kind: &str, k: usize, custom: Option<&[f64]>) -> Vec<Vec<f64>> {
    if k < 2 {
        return Vec::new();
    }
    match kind {
        "custom" => match custom {
            Some(coefficients) if coefficients.len() == k => vec![coefficients.to_vec()],
            _ => Vec::new(),
        },
        "helmert" => (1..k)
            .map(|j| {
                let mut c = vec![0.0; k];
                for entry in c.iter_mut().take(j) {
                    *entry = 1.0;
                }
                c[j] = -(j as f64);
                c
            })
            .collect(),
        "deviation" => (0..k - 1)
            .map(|j| {
                let mut c = vec![-1.0; k];
                c[j] = (k - 1) as f64;
                c
            })
            .collect(),
        "simple" => (1..k)
            .map(|j| {
                let mut c = vec![0.0; k];
                c[0] = -1.0;
                c[j] = 1.0;
                c
            })
            .collect(),
        "difference" => (1..k)
            .map(|j| {
                let mut c = vec![0.0; k];
                c[j] = 1.0;
                for entry in c.iter_mut().take(j) {
                    *entry = -1.0 / j as f64;
                }
                c
            })
            .collect(),
        "repeated" => (1..k)
            .map(|j| {
                let mut c = vec![0.0; k];
                c[j - 1] = -1.0;
                c[j] = 1.0;
                c
            })
            .collect(),
        _ => Vec::new(),
    }
}
