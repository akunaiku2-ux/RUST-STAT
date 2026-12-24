use std::collections::BTreeMap;

use stat_math::random::RandomBits;

use crate::error::ResampleError;
use crate::replicate::{Observe, replicate};
use crate::stream::Streams;

/// Statistics closer than this, relative to the largest one, count as equal. Rounding errors would
/// otherwise split ties, which can only make a p-value too small.
const TIE: f64 = 1e-12;

/// All ways to assign the observed labels to the observations.
///
/// Labels are exchanged only within strata.
///
/// ```
/// use stat_resample::Arrangements;
///
/// let groups = Arrangements::new(&[0, 0, 1, 1], None).unwrap();
/// assert_eq!(groups.count(), Some(6));
/// ```
#[derive(Debug, Clone)]
pub struct Arrangements {
    labels: Vec<usize>,
    strata: Vec<Stratum>,
    count: Option<u64>,
}

#[derive(Debug, Clone)]
struct Stratum {
    rows: Vec<usize>,
    /// Labels in increasing order, and how often each occurs.
    frequencies: Vec<(usize, u64)>,
    count: Option<u64>,
}

impl Arrangements {
    /// `strata` holds one stratum label per observation.
    pub fn new(labels: &[usize], strata: Option<&[usize]>) -> Result<Self, ResampleError> {
        if labels.is_empty() {
            return Err(ResampleError::TooFew("there are no observations"));
        }
        let mut members: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        match strata {
            None => {
                members.insert(0, (0..labels.len()).collect());
            }
            Some(strata) if strata.len() == labels.len() => {
                for (row, stratum) in strata.iter().enumerate() {
                    members.entry(*stratum).or_default().push(row);
                }
            }
            Some(_) => {
                return Err(ResampleError::Invalid(
                    "there is not one stratum per observation",
                ));
            }
        }
        let strata: Vec<Stratum> = members
            .into_values()
            .map(|rows| {
                let mut frequencies = BTreeMap::new();
                for &row in &rows {
                    *frequencies.entry(labels[row]).or_insert(0) += 1;
                }
                let frequencies: Vec<(usize, u64)> = frequencies.into_iter().collect();
                Stratum {
                    count: multinomial(&frequencies),
                    rows,
                    frequencies,
                }
            })
            .collect();
        let count = strata.iter().try_fold(1_u64, |product, stratum| {
            product.checked_mul(stratum.count?)
        });
        Ok(Self {
            labels: labels.to_vec(),
            strata,
            count,
        })
    }

    /// Number of different arrangements, unless it exceeds the range of `u64`.
    pub fn count(&self) -> Option<u64> {
        self.count
    }

    /// Arrangement with a number below [`Self::count`]. The numbers follow the lexicographic order
    /// within strata.
    ///
    /// # Panics
    ///
    /// If there is no such arrangement.
    pub fn arrangement(&self, number: u64) -> Vec<usize> {
        assert!(
            self.count.is_some_and(|count| number < count),
            "there is no arrangement with this number"
        );
        let mut rest = number;
        let mut result = self.labels.clone();
        for stratum in &self.strata {
            let count = stratum.count.unwrap_or(1);
            stratum.write(rest % count, count, &mut result);
            rest /= count;
        }
        result
    }

    /// A random arrangement, all being equally likely.
    pub fn draw(&self, random: &mut impl RandomBits) -> Vec<usize> {
        let mut result = self.labels.clone();
        for stratum in &self.strata {
            let mut labels: Vec<usize> = stratum.rows.iter().map(|&row| self.labels[row]).collect();
            random.shuffle(&mut labels);
            for (&row, label) in stratum.rows.iter().zip(labels) {
                result[row] = label;
            }
        }
        result
    }
}

impl Stratum {
    fn write(&self, mut number: u64, count: u64, result: &mut [usize]) {
        let mut frequencies = self.frequencies.clone();
        // Arrangements of the labels that are left.
        let mut count = u128::from(count);
        for (position, &row) in self.rows.iter().enumerate() {
            let left = (self.rows.len() - position) as u128;
            for (label, frequency) in &mut frequencies {
                // The share of the arrangements that begin with this label.
                let share = count * u128::from(*frequency) / left;
                if u128::from(number) < share {
                    result[row] = *label;
                    *frequency -= 1;
                    count = share;
                    break;
                }
                number -= share as u64;
            }
        }
    }
}

fn multinomial(frequencies: &[(usize, u64)]) -> Option<u64> {
    let mut total = 0;
    let mut result = 1_u64;
    for &(_, frequency) in frequencies {
        total += frequency;
        result = result.checked_mul(binomial(total, frequency)?)?;
    }
    Some(result)
}

fn binomial(n: u64, k: u64) -> Option<u64> {
    let mut result = 1_u64;
    for i in 0..k.min(n - k) {
        // The products of consecutive factors stay integers and never decrease.
        let next = u128::from(result) * u128::from(n - i) / u128::from(i + 1);
        result = u64::try_from(next).ok()?;
    }
    Some(result)
}

/// Which statistics count as evidence against the null hypothesis.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tail {
    /// Small values.
    Lower,
    /// Large values. Also for statistics that measure a distance, such as an absolute difference.
    Upper,
    /// Twice the smaller of both p-values, at most 1.
    TwoSided,
}

/// Result of [`permutation_test`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PermutationTest {
    pub observed: f64,
    pub p_value: f64,
    /// Arrangements that were evaluated.
    pub arrangements: usize,
    /// All arrangements were evaluated, so the p-value has no simulation error.
    pub exact: bool,
    /// Arrangements without a defined statistic. They count as evidence for the null hypothesis.
    pub undefined: usize,
}

/// Tests whether the labels are exchangeable.
///
/// All arrangements are evaluated if there are at most `draws` of them. Otherwise `draws` random ones
/// are, and the observed one is added, so that the p-value is valid and never zero (Phipson and Smyth
/// 2010, doi:10.2202/1544-6115.1585).
///
/// ```
/// use stat_resample::{Arrangements, Streams, Tail, permutation_test, unobserved};
///
/// let values = [1.0, 2.0, 3.0, 4.0, 5.0, 6.0];
/// let groups = Arrangements::new(&[0, 0, 0, 1, 1, 1], None).unwrap();
/// let sum = |labels: &[usize]| values.iter().zip(labels).map(|(x, g)| x * *g as f64).sum();
/// let test = permutation_test(&groups, sum, 999, Tail::Upper, &Streams::new(1), &unobserved);
/// assert_eq!(test.unwrap().p_value, 1.0 / 20.0);
/// ```
pub fn permutation_test(
    arrangements: &Arrangements,
    statistic: impl Fn(&[usize]) -> f64 + Sync,
    draws: usize,
    tail: Tail,
    streams: &Streams,
    observe: &Observe<'_>,
) -> Result<PermutationTest, ResampleError> {
    if draws == 0 {
        return Err(ResampleError::TooFew("there must be at least one draw"));
    }
    let observed = statistic(&arrangements.labels);
    if observed.is_nan() {
        return Err(ResampleError::Degenerate(
            "the statistic is not defined for the observed data",
        ));
    }
    let all = arrangements.count.filter(|&count| count <= draws as u64);
    let count = all.map_or(draws, |count| count as usize);
    let values = replicate(count, streams, observe, |i, random| {
        statistic(&match all {
            Some(_) => arrangements.arrangement(i as u64),
            None => arrangements.draw(random),
        })
    })?;
    let finite = values
        .iter()
        .chain([&observed])
        .filter(|value| value.is_finite());
    let tie = TIE * finite.fold(0.0_f64, |max, value| max.max(value.abs()));
    let undefined = values.iter().filter(|value| value.is_nan()).count();
    let share = |extreme: &dyn Fn(f64) -> bool| {
        let extreme = values.iter().filter(|value| extreme(**value)).count() + undefined;
        // The observed arrangement is among all of them, but not among random ones.
        let extra = usize::from(all.is_none());
        (extreme + extra) as f64 / (count + extra) as f64
    };
    let lower = share(&|value| value <= observed + tie);
    let upper = share(&|value| value >= observed - tie);
    Ok(PermutationTest {
        observed,
        p_value: match tail {
            Tail::Lower => lower,
            Tail::Upper => upper,
            Tail::TwoSided => (2.0 * lower.min(upper)).min(1.0),
        },
        arrangements: count,
        exact: all.is_some(),
        undefined,
    })
}
