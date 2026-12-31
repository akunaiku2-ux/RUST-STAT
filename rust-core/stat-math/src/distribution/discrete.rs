//! Discrete distributions.

use super::{Discrete, ParameterError, non_negative, positive};
use crate::random::{RandomBits, log_concave};
use crate::special::{Tails, beta_tails_at, gamma_tails, ln_binomial_weight, ln_gamma_weight};
use crate::summation::two_prod;

/// Largest count that `f64` represents together with all smaller ones.
const MAX_COUNT: u64 = 1 << 53;

const CERTAIN: Tails = Tails {
    lower: 1.0,
    upper: 0.0,
};

fn count(parameter: &'static str, value: u64) -> Result<u64, ParameterError> {
    if value <= MAX_COUNT {
        Ok(value)
    } else {
        Err(ParameterError {
            parameter,
            requirement: "at most 2^53",
        })
    }
}

/// `x - n p` with a single rounding error.
fn minus_product(x: f64, n: f64, p: f64) -> f64 {
    let (product, error) = two_prod(n, p);
    (x - product) - error
}

/// Number of successes in `trials` independent trials.
///
/// ```
/// use stat_math::distribution::{Binomial, Discrete};
/// let coin = Binomial::new(10, 0.5).unwrap();
/// assert!((coin.pmf(5) - 252.0 / 1024.0).abs() < 1e-15);
/// assert_eq!(coin.quantile(0.5), Some(5));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Binomial {
    trials: u64,
    p: f64,
}

impl Binomial {
    /// Creates the binomial distribution for `trials` trials with success probability `p` in [0, 1].
    pub fn new(trials: u64, p: f64) -> Result<Self, ParameterError> {
        if !(0.0..=1.0).contains(&p) {
            return Err(ParameterError {
                parameter: "probability",
                requirement: "between 0 and 1",
            });
        }
        Ok(Self {
            trials: count("number of trials", trials)?,
            p,
        })
    }
}

impl Discrete for Binomial {
    fn support(&self) -> (u64, Option<u64>) {
        (0, Some(self.trials))
    }

    fn mean(&self) -> f64 {
        self.trials as f64 * self.p
    }

    fn ln_pmf(&self, k: u64) -> f64 {
        if k > self.trials {
            return f64::NEG_INFINITY;
        }
        let (x, y) = (k as f64, (self.trials - k) as f64);
        let difference = minus_product(x, self.trials as f64, self.p);
        ln_binomial_weight(x, y, self.p, 1.0 - self.p, difference)
    }

    fn tails(&self, k: u64) -> Tails {
        if k >= self.trials {
            return CERTAIN;
        }
        // P(X <= k) = I_q(n - k, k + 1)
        let q = 1.0 - self.p;
        let (a, b) = ((self.trials - k) as f64, (k + 1) as f64);
        let lambda = -minus_product(k as f64, self.trials as f64, self.p) - q;
        beta_tails_at(a, b, q, self.p, lambda)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> u64 {
        let mode = ((self.trials as f64 + 1.0) * self.p) as u64;
        log_concave(random, mode.min(self.trials), |k| self.ln_pmf(k))
    }
}

/// Poisson distribution.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Poisson {
    mean: f64,
}

impl Poisson {
    /// Creates the Poisson distribution with the given positive mean.
    pub fn new(mean: f64) -> Result<Self, ParameterError> {
        if mean > MAX_COUNT as f64 {
            return Err(ParameterError {
                parameter: "mean",
                requirement: "at most 2^53",
            });
        }
        Ok(Self {
            mean: non_negative("mean", mean)?,
        })
    }
}

impl Discrete for Poisson {
    fn support(&self) -> (u64, Option<u64>) {
        (0, None)
    }

    fn mean(&self) -> f64 {
        self.mean
    }

    fn ln_pmf(&self, k: u64) -> f64 {
        ln_gamma_weight(k as f64, self.mean)
    }

    fn tails(&self, k: u64) -> Tails {
        // P(X <= k) = Q(k + 1, mean)
        let gamma = gamma_tails(k as f64 + 1.0, self.mean);
        Tails {
            lower: gamma.upper,
            upper: gamma.lower,
        }
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> u64 {
        log_concave(random, self.mean as u64, |k| self.ln_pmf(k))
    }
}

/// Number of failures before the success number `size`. `size` need not be an integer.
///
/// Count models use the mean `m` and the dispersion `alpha`, with variance `m + alpha m^2`. That is
/// [`NegativeBinomial::with_mean`] with `size = 1 / alpha`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NegativeBinomial {
    size: f64,
    mean: f64,
    /// Probabilities of a success and of a failure.
    p: f64,
    q: f64,
}

impl NegativeBinomial {
    /// Creates the negative binomial distribution: positive `size` and success probability `p` in (0, 1].
    pub fn new(size: f64, p: f64) -> Result<Self, ParameterError> {
        let size = positive("size", size)?;
        if !(p > 0.0 && p <= 1.0) {
            return Err(ParameterError {
                parameter: "probability",
                requirement: "greater than 0 and at most 1",
            });
        }
        let q = 1.0 - p;
        let mean = Poisson::new(size * (q / p))?.mean;
        Ok(Self { size, mean, p, q })
    }

    /// The distribution with the given mean. It approaches the Poisson distribution as `size`
    /// grows, where `p` would round to 1.
    pub fn with_mean(size: f64, mean: f64) -> Result<Self, ParameterError> {
        let size = positive("size", size)?;
        let mean = Poisson::new(mean)?.mean;
        let odds = mean / size;
        Ok(Self {
            size,
            mean,
            p: 1.0 / (1.0 + odds),
            q: odds / (1.0 + odds),
        })
    }
}

impl Discrete for NegativeBinomial {
    fn support(&self) -> (u64, Option<u64>) {
        (0, None)
    }

    fn mean(&self) -> f64 {
        self.mean
    }

    fn ln_pmf(&self, k: u64) -> f64 {
        let failures = k as f64;
        // size q - k p, where size q = mean p
        let difference = self.p * (self.mean - failures);
        ln_binomial_weight(self.size, failures, self.p, self.q, difference)
            - libm::log1p(failures / self.size)
    }

    fn tails(&self, k: u64) -> Tails {
        // P(X <= k) = I_p(size, k + 1)
        let b = k as f64 + 1.0;
        let lambda = self.p * (self.mean - b);
        beta_tails_at(self.size, b, self.p, self.q, lambda)
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> u64 {
        // A Poisson value whose mean has a gamma distribution.
        let mean = self.mean / self.size * libm::exp(random.ln_gamma_variate(self.size));
        Poisson { mean }.sample(random)
    }
}

/// Number of marked items in a sample of `draws` items, taken without replacement from a population
/// of `population` items of which `marked` are marked.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hypergeometric {
    population: u64,
    marked: u64,
    draws: u64,
}

impl Hypergeometric {
    /// Creates the hypergeometric distribution for `draws` draws without replacement from a population of `population` with `marked` marked items.
    pub fn new(population: u64, marked: u64, draws: u64) -> Result<Self, ParameterError> {
        let population = count("population size", population)?;
        let within = |parameter, value| {
            if value <= population {
                Ok(value)
            } else {
                Err(ParameterError {
                    parameter,
                    requirement: "at most the population size",
                })
            }
        };
        Ok(Self {
            population,
            marked: within("number of marked items", marked)?,
            draws: within("number of draws", draws)?,
        })
    }

    /// Sum of the probabilities from `start` outwards. `ratio(k)` is the probability of the next
    /// value divided by that of the `k`-th, and becomes 0 at the end of the support.
    fn sum_outwards(&self, start: u64, step: i64, ratio: impl Fn(f64) -> f64) -> f64 {
        let mut term = 1.0;
        let mut sum = 1.0;
        let mut k = start as f64;
        loop {
            term *= ratio(k);
            let next = sum + term;
            if next == sum {
                return sum * self.pmf(start);
            }
            sum = next;
            k += step as f64;
        }
    }
}

impl Discrete for Hypergeometric {
    fn support(&self) -> (u64, Option<u64>) {
        let low = (self.marked + self.draws).saturating_sub(self.population);
        (low, Some(self.marked.min(self.draws)))
    }

    fn mean(&self) -> f64 {
        if self.population == 0 {
            return 0.0;
        }
        self.marked as f64 * (self.draws as f64 / self.population as f64)
    }

    fn ln_pmf(&self, k: u64) -> f64 {
        let (low, high) = self.support();
        if k < low || high.is_some_and(|high| k > high) {
            return f64::NEG_INFINITY;
        }
        if self.population == 0 {
            return 0.0;
        }
        let total = self.population as f64;
        let p = self.draws as f64 / total;
        let q = (self.population - self.draws) as f64 / total;
        let unmarked = self.population - self.marked;
        // Exact numerator of k - marked * draws / population.
        let numerator = i128::from(k) * i128::from(self.population)
            - i128::from(self.marked) * i128::from(self.draws);
        let difference = numerator as f64 / total;
        let k = (k, self.draws - k);
        ln_binomial_weight(k.0 as f64, (self.marked - k.0) as f64, p, q, difference)
            + ln_binomial_weight(k.1 as f64, (unmarked - k.1) as f64, p, q, -difference)
            - ln_binomial_weight(
                self.draws as f64,
                (self.population - self.draws) as f64,
                p,
                q,
                0.0,
            )
    }

    fn tails(&self, k: u64) -> Tails {
        let (low, high) = self.support();
        if k < low {
            return Tails {
                lower: 0.0,
                upper: 1.0,
            };
        }
        if high.is_some_and(|high| k >= high) {
            return CERTAIN;
        }
        let (marked, draws) = (self.marked as f64, self.draws as f64);
        // Number of unmarked items that are not drawn, minus the number of marked items drawn.
        let rest = self.population as f64 - marked - draws;
        if (k as f64) < self.mean() {
            let lower = self.sum_outwards(k, -1, |k| {
                k * (rest + k) / ((marked - k + 1.0) * (draws - k + 1.0))
            });
            Tails {
                lower,
                upper: 1.0 - lower,
            }
        } else {
            let upper = self.sum_outwards(k + 1, 1, |k| {
                (marked - k) * (draws - k) / ((k + 1.0) * (rest + k + 1.0))
            });
            Tails {
                lower: 1.0 - upper,
                upper,
            }
        }
    }

    fn sample<R: RandomBits + ?Sized>(&self, random: &mut R) -> u64 {
        let (low, high) = self.support();
        let mode = (u128::from(self.draws) + 1) * (u128::from(self.marked) + 1)
            / (u128::from(self.population) + 2);
        let mode = (mode as u64).clamp(low, high.unwrap_or(low));
        log_concave(random, mode, |k| self.ln_pmf(k))
    }
}
