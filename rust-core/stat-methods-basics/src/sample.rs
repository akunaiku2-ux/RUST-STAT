//! Statistics of one sample with frequency weights: a case with weight 3 counts as three equal
//! cases. Specification: `docs/literature/descriptives.md`.

use stat_math::summation::{dot, sum, two_sum};

/// Relative rounding error allowed when a cumulative weight is compared with a rank.
const SLACK: f64 = 8.0 * f64::EPSILON;

/// How a percentile is found, by the numbers of Hyndman and Fan (1996).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuantileRule {
    /// Type 2: the empirical distribution, averaged where it is flat.
    Averaged,
    /// Type 6: position `(n + 1) p`.
    Weibull,
    /// Type 7: position `(n - 1) p + 1`.
    Linear,
    /// Type 8: position `(n + 1/3) p + 1/3`, approximately median-unbiased.
    MedianUnbiased,
}

/// Values in ascending order with frequency weights.
#[derive(Debug, Clone)]
pub struct Sample {
    values: Vec<f64>,
    /// Weights and their running totals; `None` when every weight is 1.
    weights: Option<(Vec<f64>, Vec<f64>)>,
    total: f64,
}

/// Moments of a sample.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Moments {
    /// Number of cases, or the sum of the weights.
    pub n: f64,
    pub sum: f64,
    pub mean: f64,
    /// With divisor `n - 1`; `NaN` for `n <= 1`.
    pub variance: f64,
    pub sd: f64,
    /// `m3 / m2^1.5`; `NaN` for a constant sample.
    pub g1: f64,
    /// `m4 / m2^2`, which is 3 for a normal distribution; `NaN` for a constant sample.
    pub b2: f64,
}

/// A symmetrically trimmed mean.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Trimmed {
    pub mean: f64,
    /// Tukey and McLaughlin's standard error; `NaN` when at most one case is left.
    pub se: f64,
    pub df: f64,
}

impl Sample {
    /// # Panics
    ///
    /// When the numbers of values and weights differ.
    pub fn new(mut values: Vec<f64>, weights: Option<Vec<f64>>) -> Self {
        let Some(weights) = weights else {
            values.sort_unstable_by(f64::total_cmp);
            let total = values.len() as f64;
            return Self {
                values,
                weights: None,
                total,
            };
        };
        assert_eq!(values.len(), weights.len(), "one weight for each value");
        let mut pairs: Vec<(f64, f64)> = values.into_iter().zip(weights).collect();
        // The weights take part, so that the result does not depend on the order of the cases.
        pairs.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let (values, weights): (Vec<f64>, Vec<f64>) = pairs.into_iter().unzip();
        let (mut running, mut correction) = (0.0, 0.0);
        let upto: Vec<f64> = weights
            .iter()
            .map(|&weight| {
                let (next, error) = two_sum(running, weight);
                running = next;
                correction += error;
                running + correction
            })
            .collect();
        let total = upto.last().copied().unwrap_or(0.0);
        Self {
            values,
            weights: Some((weights, upto)),
            total,
        }
    }

    /// The values in ascending order.
    pub fn values(&self) -> &[f64] {
        &self.values
    }

    /// Number of cases, or the sum of the weights.
    pub fn n(&self) -> f64 {
        self.total
    }

    pub fn min(&self) -> f64 {
        self.values.first().copied().unwrap_or(f64::NAN)
    }

    pub fn max(&self) -> f64 {
        self.values.last().copied().unwrap_or(f64::NAN)
    }

    /// Whether there are no two different values.
    pub fn is_constant(&self) -> bool {
        self.values.is_empty() || self.min() == self.max()
    }

    fn weight(&self, index: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |(w, _)| w[index])
    }

    /// Sum of the weights up to and including this value.
    fn upto(&self, index: usize) -> f64 {
        let count = || (index + 1) as f64;
        self.weights.as_ref().map_or_else(count, |(_, c)| c[index])
    }

    /// The first value whose running weight satisfies `reached`, which must be monotone.
    fn first(&self, reached: impl Fn(f64) -> bool) -> f64 {
        let index = match &self.weights {
            Some((_, upto)) => upto.partition_point(|&c| !reached(c)),
            None => {
                let (mut low, mut high) = (0, self.values.len());
                while low < high {
                    let middle = low + (high - low) / 2;
                    if reached((middle + 1) as f64) {
                        high = middle;
                    } else {
                        low = middle + 1;
                    }
                }
                low
            }
        };
        self.values
            .get(index)
            .copied()
            .unwrap_or_else(|| self.max())
    }

    /// The first value with a running weight of at least `rank`: the order statistic of an integer
    /// rank.
    fn at(&self, rank: f64) -> f64 {
        self.first(|upto| upto * (1.0 + SLACK) >= rank)
    }

    /// The first value with a running weight above `rank`.
    fn after(&self, rank: f64) -> f64 {
        self.first(|upto| upto > rank * (1.0 + SLACK))
    }

    /// The percentile for `0 <= percent <= 100`; `NaN` without values.
    ///
    /// Positions beyond the first or last case give the smallest or largest value. A position is one
    /// quotient of exact numbers when the weights and `percent` are integers, so that it cannot miss
    /// an integer by rounding.
    pub fn percentile(&self, percent: f64, rule: QuantileRule) -> f64 {
        if self.values.is_empty() {
            return f64::NAN;
        }
        let n = self.total;
        let position = match rule {
            QuantileRule::Averaged => {
                let rank = n * percent / 100.0;
                let (low, high) = (self.at(rank), self.after(rank));
                return low + 0.5 * (high - low);
            }
            QuantileRule::Weibull => (n + 1.0) * percent / 100.0,
            QuantileRule::Linear => ((n - 1.0) * percent + 100.0) / 100.0,
            QuantileRule::MedianUnbiased => ((3.0 * n + 1.0) * percent + 100.0) / 300.0,
        };
        let position = position.min(n).max(1.0);
        let rank = position.floor();
        let (low, high) = (self.at(rank), self.at(rank + 1.0));
        low + (position - rank) * (high - low)
    }

    pub fn median(&self) -> f64 {
        self.percentile(50.0, QuantileRule::Averaged)
    }

    /// Tukey's lower and upper hinge, at depth `(floor((n + 1) / 2) + 1) / 2` from each end.
    pub fn hinges(&self) -> (f64, f64) {
        if self.values.is_empty() {
            return (f64::NAN, f64::NAN);
        }
        let depth = (((self.total + 1.0) / 2.0).floor() + 1.0) / 2.0;
        let average = |a: f64, b: f64| {
            let (low, high) = (self.at(a), self.at(b));
            low + 0.5 * (high - low)
        };
        let (near, far) = (depth.floor(), depth.ceil());
        let from_above = |depth: f64| self.total + 1.0 - depth;
        (
            average(near, far),
            average(from_above(far), from_above(near)),
        )
    }

    /// The mean without `percent` of the cases at each end, for `0 <= percent < 50`.
    ///
    /// If that is not a whole number of cases, the outermost remaining case counts in part.
    pub fn trimmed(&self, percent: f64) -> Trimmed {
        let n = self.total;
        let cut = n * percent / 100.0;
        let left = n - 2.0 * cut;
        if self.values.is_empty() || left <= 0.0 {
            return Trimmed {
                mean: f64::NAN,
                se: f64::NAN,
                df: f64::NAN,
            };
        }
        let mut kept = Vec::with_capacity(self.values.len());
        let mut before = 0.0_f64;
        for index in 0..self.values.len() {
            let upto = self.upto(index);
            kept.push((upto.min(n - cut) - before.max(cut)).max(0.0));
            before = upto;
        }
        let share = sum(&kept);
        let centre = self.middle();
        let away: Vec<f64> = self.values.iter().map(|x| x - centre).collect();
        let mean = dot(&kept, &away) / share;
        // The Winsorised sample repeats the outermost remaining values instead of the cut ones.
        let low = self.after(cut) - centre;
        let high = self.at(n - cut) - centre;
        let winsorised = (dot(&kept, &away) + cut * (low + high)) / n;
        let square = |x: f64| (x - winsorised) * (x - winsorised);
        let squares: Vec<f64> = away.iter().map(|&x| square(x)).collect();
        let total = dot(&kept, &squares) + cut * (square(low) + square(high));
        let df = left - 1.0;
        Trimmed {
            mean: centre + mean,
            se: if df > 0.0 {
                (total / (left * df)).sqrt()
            } else {
                f64::NAN
            },
            df,
        }
    }

    /// A value near the centre; differences from it lose fewer digits.
    fn middle(&self) -> f64 {
        self.min() + 0.5 * (self.max() - self.min())
    }

    pub fn moments(&self) -> Moments {
        let n = self.total;
        let total = match &self.weights {
            Some((weights, _)) => dot(weights, &self.values),
            None => sum(&self.values),
        };
        let start = total / n;
        let varies = n > 1.0;
        if self.is_constant() || !start.is_finite() {
            let constant = !self.values.is_empty() && self.is_constant();
            return Moments {
                n,
                sum: total,
                mean: if constant { self.min() } else { start },
                variance: if constant && varies { 0.0 } else { f64::NAN },
                sd: if constant && varies { 0.0 } else { f64::NAN },
                g1: f64::NAN,
                b2: f64::NAN,
            };
        }
        // Deviations in units of a power of two near the largest one, which costs no digits and
        // keeps the fourth powers in range.
        let reach = (self.max() - start).max(start - self.min());
        let (_, exponent) = libm::frexp(reach);
        let mut z: Vec<f64> = self
            .values
            .iter()
            .map(|x| libm::ldexp(x - start, -exponent))
            .collect();
        let shift = self.weighted_sum(&z) / n;
        for z in &mut z {
            *z -= shift;
        }
        let mut power = z.clone();
        let mut next = || {
            for (power, z) in power.iter_mut().zip(&z) {
                *power *= z;
            }
            self.weighted_sum(&power)
        };
        let (s2, s3, s4) = (next(), next(), next());
        let m2 = s2 / n;
        let sd = if varies {
            libm::ldexp((s2 / (n - 1.0)).sqrt(), exponent)
        } else {
            f64::NAN
        };
        Moments {
            n,
            sum: total,
            mean: start + libm::ldexp(shift, exponent),
            variance: if varies {
                libm::ldexp(s2 / (n - 1.0), 2 * exponent)
            } else {
                f64::NAN
            },
            sd,
            g1: s3 / n / (m2 * m2.sqrt()),
            b2: s4 / n / (m2 * m2),
        }
    }

    fn weighted_sum(&self, values: &[f64]) -> f64 {
        match &self.weights {
            Some((weights, _)) => dot(weights, values),
            None => sum(values),
        }
    }

    /// The different values, each with its weight.
    pub fn distinct(&self) -> Vec<(f64, f64)> {
        let mut distinct: Vec<(f64, f64)> = Vec::new();
        for (index, &value) in self.values.iter().enumerate() {
            match distinct.last_mut() {
                Some((last, weight)) if *last == value => *weight += self.weight(index),
                _ => distinct.push((value, self.weight(index))),
            }
        }
        distinct
    }
}

impl Moments {
    /// Standard error of the mean.
    pub fn se(&self) -> f64 {
        self.sd / self.n.sqrt()
    }

    /// The skewness `G1`, unbiased for normal data; `NaN` for `n <= 2`.
    pub fn skewness(&self) -> f64 {
        let n = self.n;
        if n > 2.0 {
            self.g1 * (n * (n - 1.0)).sqrt() / (n - 2.0)
        } else {
            f64::NAN
        }
    }

    /// The excess kurtosis `G2`, unbiased for normal data; `NaN` for `n <= 3`.
    pub fn excess_kurtosis(&self) -> f64 {
        let n = self.n;
        if n > 3.0 {
            (n - 1.0) / ((n - 2.0) * (n - 3.0)) * ((n + 1.0) * (self.b2 - 3.0) + 6.0)
        } else {
            f64::NAN
        }
    }
}

/// Standard error of the skewness `G1` for normal data; `NaN` for `n <= 2`.
pub fn skewness_se(n: f64) -> f64 {
    if n > 2.0 {
        (6.0 * n * (n - 1.0) / ((n - 2.0) * (n + 1.0) * (n + 3.0))).sqrt()
    } else {
        f64::NAN
    }
}

/// Standard error of the excess kurtosis `G2` for normal data; `NaN` for `n <= 3`.
pub fn kurtosis_se(n: f64) -> f64 {
    if n > 3.0 {
        2.0 * skewness_se(n) * ((n * n - 1.0) / ((n - 3.0) * (n + 5.0))).sqrt()
    } else {
        f64::NAN
    }
}
