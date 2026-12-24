//! Statistics for the equality of variances, from the weighted values of each group.

use stat_math::distribution::{ChiSquared, Continuous, FisherF};
use stat_math::summation::{dot, sum};

/// The test of Levene: an analysis of variance of the distances from the centre of each group.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Levene {
    /// `NaN` if the distances do not vary within any group.
    pub f: f64,
    pub df1: f64,
    pub df2: f64,
    /// Satterthwaite's denominator degrees of freedom, which allow for unequal variances of the
    /// distances.
    pub adjusted_df2: f64,
}

impl Levene {
    pub fn p(&self, df2: f64) -> f64 {
        FisherF::new(self.df1, df2).map_or(f64::NAN, |law| law.sf(self.f))
    }
}

/// The values of a group and, if they are weighted, their weights.
pub type Cases<'a> = (&'a [f64], Option<&'a [f64]>);

fn total((values, weights): &Cases<'_>) -> f64 {
    weights.map_or(values.len() as f64, sum)
}

fn weighted_sum(weights: Option<&[f64]>, values: &[f64]) -> f64 {
    weights.map_or_else(|| sum(values), |weights| dot(weights, values))
}

/// The test of Levene around the given centres. Groups without cases do not count; with fewer than
/// two other groups, or if no value differs from its centre, `f` is `NaN`.
pub fn levene(groups: &[Cases<'_>], centres: &[f64]) -> Levene {
    let mut sizes = Vec::new();
    let mut means = Vec::new();
    let mut squares = Vec::new();
    let mut varies = false;
    // In units of the largest distance, so that squares stay in range.
    let pairs = || groups.iter().zip(centres);
    let far = |((values, _), centre): (&Cases<'_>, &f64)| {
        let distances = values.iter().map(|x| (x - centre).abs());
        distances.fold(0.0_f64, f64::max)
    };
    let unit = pairs().map(far).fold(0.0_f64, f64::max);
    for (cases, centre) in pairs().filter(|((values, _), _)| unit > 0.0 && !values.is_empty()) {
        let (values, weights) = *cases;
        let distances: Vec<f64> = values.iter().map(|x| (x - centre).abs() / unit).collect();
        let size = total(cases);
        let mean = weighted_sum(weights, &distances) / size;
        let largest = values.iter().fold(0.0_f64, |m, x| m.max(x.abs())) / unit;
        // Distances that are equal in exact arithmetic differ by the rounding of the centre.
        varies |= distances
            .iter()
            .any(|z| (z - mean).abs() > 16.0 * f64::EPSILON * largest);
        let square: Vec<f64> = distances.iter().map(|z| (z - mean) * (z - mean)).collect();
        sizes.push(size);
        means.push(mean);
        squares.push(weighted_sum(weights, &square));
    }
    let n = sum(&sizes);
    let k = sizes.len() as f64;
    let within = sum(&squares);
    if k < 2.0 || n - k <= 0.0 || !varies {
        return Levene {
            f: f64::NAN,
            df1: k - 1.0,
            df2: n - k,
            adjusted_df2: f64::NAN,
        };
    }
    let grand = dot(&sizes, &means) / n;
    let between: Vec<f64> = means.iter().map(|m| (m - grand) * (m - grand)).collect();
    let shares: Vec<f64> = squares.iter().map(|u| u / within).collect();
    let terms = shares.iter().zip(&sizes).filter(|(share, _)| **share > 0.0);
    let terms: Vec<f64> = terms
        .map(|(share, size)| share * share / (size - 1.0))
        .collect();
    // Fractional weights can leave a group with less than one degree of freedom.
    let adjusted = 1.0 / sum(&terms);
    Levene {
        f: dot(&sizes, &between) / (k - 1.0) / (within / (n - k)),
        df1: k - 1.0,
        df2: n - k,
        adjusted_df2: if terms.iter().all(|term| *term > 0.0) {
            adjusted
        } else {
            f64::NAN
        },
    }
}

/// The test of Bartlett.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bartlett {
    pub statistic: f64,
    pub df: f64,
    /// The divisor that improves the chi-squared approximation.
    pub correction: f64,
    pub p: f64,
}

/// The test of Bartlett from the size and the variance of each group.
///
/// `None` with fewer than two groups, or if a group has at most one case or no variation.
pub fn bartlett(groups: &[(f64, f64)]) -> Option<Bartlett> {
    let usable = |&(n, variance): &(f64, f64)| n > 1.0 && variance > 0.0 && variance.is_finite();
    if groups.len() < 2 || !groups.iter().all(usable) {
        return None;
    }
    let df: Vec<f64> = groups.iter().map(|group| group.0 - 1.0).collect();
    let all = sum(&df);
    // Shares of the degrees of freedom keep the pooled variance in range.
    let shares: Vec<f64> = df.iter().map(|df| df / all).collect();
    let variances: Vec<f64> = groups.iter().map(|group| group.1).collect();
    let pooled = dot(&shares, &variances);
    let logs: Vec<f64> = variances.iter().map(|v| libm::log(pooled / v)).collect();
    let less = groups.len() as f64 - 1.0;
    let inverse: Vec<f64> = df.iter().map(|df| 1.0 / df).collect();
    let correction = 1.0 + (sum(&inverse) - 1.0 / all) / (3.0 * less);
    let statistic = (dot(&df, &logs) / correction).max(0.0);
    Some(Bartlett {
        statistic,
        df: less,
        correction,
        p: ChiSquared::new(less).map_or(f64::NAN, |law| law.sf(statistic)),
    })
}
