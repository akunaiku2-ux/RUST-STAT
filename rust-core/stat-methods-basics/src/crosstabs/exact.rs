//! Fisher's exact test, and exact limits for the odds ratio of a 2 x 2 table.

use std::cmp::Ordering;

use stat_math::distribution::{Discrete, Hypergeometric};
use stat_math::root::find_root;

/// Two tables count as equally probable when their probabilities differ by less than this share.
///
/// Rounding causes differences of about 1e-14. The closest pair of unequal probabilities among all
/// tables of up to 120 cases differs by 7e-6.
const TIE: f64 = 1e-10;

/// The most values of a cell for which the Baptista-Pike limits are calculated.
const VALUES: f64 = 100_000.0;

/// P-values of Fisher's exact test.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FisherTest {
    /// Probability of all tables that are no more probable than the observed one.
    pub two_sided: f64,
    /// Probability of the observed table and the more extreme ones in the same direction.
    pub one_sided: f64,
    /// The two-sided p-value minus half the probability of the observed table.
    pub mid_p: f64,
}

/// Fisher's exact test for `[[a, b], [c, d]]`. `None` for counts that are not whole numbers.
pub fn fisher_test(a: f64, b: f64, c: f64, d: f64) -> Option<FisherTest> {
    let whole = |x: f64| x >= 0.0 && x.fract() == 0.0 && x < 1e15;
    if ![a, b, c, d].into_iter().all(whole) {
        return None;
    }
    let [a, b, c, d] = [a as u64, b as u64, c as u64, d as u64];
    let tables = Hypergeometric::new(a + b + c + d, a + b, a + c).ok()?;
    let (low, high) = tables.support();
    let high = high.unwrap_or(low);
    let at_least = |x: u64| if x == low { 1.0 } else { tables.sf(x - 1) };
    let observed = tables.ln_pmf(a);
    let above = |x: u64| tables.ln_pmf(x) > observed + TIE;
    // The probabilities rise up to the mode and fall after it, so the more probable tables lie next
    // to each other on one side of the observed one.
    let two_sided = if a < high && above(a + 1) {
        let (mut inside, mut outside) = (a + 1, high + 1);
        while outside - inside > 1 {
            let middle = inside + (outside - inside) / 2;
            if above(middle) {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        tables.cdf(a) + tables.sf(inside)
    } else if a > low && above(a - 1) {
        // The first table that is more probable lies between these two.
        let (mut first, mut inside) = (low, a - 1);
        while inside > first {
            let middle = first + (inside - first) / 2;
            if above(middle) {
                inside = middle;
            } else {
                first = middle + 1;
            }
        }
        let lower = if first > low {
            tables.cdf(first - 1)
        } else {
            0.0
        };
        lower + at_least(a)
    } else {
        1.0
    };
    let two_sided = two_sided.min(1.0);
    let one_sided = if a as f64 >= tables.mean() {
        at_least(a)
    } else {
        tables.cdf(a)
    };
    Some(FisherTest {
        two_sided,
        one_sided: one_sided.min(1.0),
        mid_p: two_sided - 0.5 * tables.pmf(a),
    })
}

/// How the p-value behind the limits is formed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Rule {
    /// Two one-sided tests, each with half of the probability outside (Cornfield).
    Tails,
    /// One two-sided test that orders the tables by their probability (Baptista and Pike 1977).
    Ordered,
}

/// The number of events in the first group when both margins are fixed, for any odds ratio.
#[derive(Debug, Clone, Copy)]
struct Conditional {
    /// Size of the first group, and number of events in both groups.
    first: f64,
    events: f64,
    /// Size of the second group minus the number of events.
    rest: f64,
    low: f64,
    high: f64,
}

impl Conditional {
    fn new(first: f64, second: f64, events: f64) -> Self {
        Self {
            first,
            events,
            rest: second - events,
            low: (events - second).max(0.0),
            high: first.min(events),
        }
    }

    /// Weight of `x + 1` divided by that of `x` for an odds ratio of one.
    fn ratio(&self, x: f64) -> f64 {
        (self.first - x) * (self.events - x) / ((x + 1.0) * (self.rest + x + 1.0))
    }

    /// The mean of `value(X)` for this logarithm of the odds ratio.
    fn mean_of(&self, ln_odds: f64, value: impl Fn(f64) -> f64) -> f64 {
        let odds = libm::exp(ln_odds);
        let ratio = |x: f64| odds * self.ratio(x);
        // The mode is the first value whose successor is not more probable.
        let (mut below, mut mode) = (self.low - 1.0, self.high);
        while mode - below > 1.0 {
            let middle = (0.5 * (below + mode)).floor();
            if ratio(middle) > 1.0 {
                below = middle;
            } else {
                mode = middle;
            }
        }
        let (mut total, mut sum) = (1.0, value(mode));
        // The terms fall at least as fast as a geometric series.
        let mut add = |x: f64, term: f64| {
            total += term;
            sum += term * value(x);
            term > 1e-20 * total
        };
        let (mut x, mut term) = (mode, 1.0);
        while x < self.high {
            term *= ratio(x);
            x += 1.0;
            if !add(x, term) {
                break;
            }
        }
        (x, term) = (mode, 1.0);
        while x > self.low {
            x -= 1.0;
            term /= ratio(x);
            if !add(x, term) {
                break;
            }
        }
        sum / total
    }
}

/// The lower limit of the odds ratio for `x1` events among `n1` cases against `x2` among `n2`.
///
/// `NaN` for counts that are not whole numbers, and for the ordered rule in very large tables.
pub(super) fn lower_limit(
    [x1, n1, x2, n2]: [f64; 4],
    outside: f64,
    rule: Rule,
    mid_p: bool,
) -> f64 {
    let whole = |x: f64| x.fract() == 0.0 && x < 1e12;
    if ![x1, n1, x2, n2].into_iter().all(whole) {
        return f64::NAN;
    }
    let tables = Conditional::new(n1, n2, x1 + x2);
    if x1 == tables.low {
        return 0.0;
    }
    let own = if mid_p { 0.5 } else { 1.0 };
    // Probability of the values from x1 on, and of those up to `last`.
    let p = |ln_odds: f64, last: f64| {
        tables.mean_of(ln_odds, |x| match x.total_cmp(&x1) {
            Ordering::Less if x > last => 0.0,
            Ordering::Equal => own,
            Ordering::Less | Ordering::Greater => 1.0,
        })
    };
    let target = match rule {
        Rule::Tails => outside / 2.0,
        Rule::Ordered => outside,
    };
    let none = tables.low - 1.0;
    // The upper tail alone rises with the odds ratio. It exceeds the target at `right`.
    let one_tail = |right: f64| {
        let mut step = 1.0;
        while p(right - step, none) > target {
            step *= 2.0;
        }
        let root = find_root(|t| p(t, none) - target, right - step, right, 1e-15);
        root.map_or(f64::NAN, libm::exp)
    };
    if rule == Rule::Tails {
        let mut right = 1.0;
        // For x1 at its maximum the mid-p value stays below 1/2.
        while p(right, none) <= target && right < 600.0 {
            right *= 2.0;
        }
        return one_tail(right);
    }
    if x1 - tables.low > VALUES {
        return f64::NAN;
    }
    // A value below x1 joins the unlikely tables when the odds ratio exceeds the point at which both
    // are equally probable. These points rise with the value, because the probabilities are
    // log-concave.
    let mut joins = Vec::new();
    let mut ln_weight = 0.0;
    let mut x = x1;
    while x > tables.low {
        x -= 1.0;
        ln_weight -= libm::log(tables.ratio(x));
        joins.push(ln_weight / (x1 - x));
    }
    joins.reverse();
    // Between two points the p-value is one minus the mean of a function that rises and falls again,
    // so it exceeds the target at one of the ends if it does so anywhere.
    if p(joins[0], none) > target {
        return one_tail(joins[0]);
    }
    for (index, &left) in joins.iter().enumerate() {
        let last = tables.low + index as f64;
        if p(left, last) > target {
            return libm::exp(left);
        }
        if let Some(&right) = joins.get(index + 1)
            && p(right, last) > target
        {
            let root = find_root(|t| p(t, last) - target, left, right, 1e-15);
            return root.map_or(f64::NAN, libm::exp);
        }
    }
    // Only for levels so low that the interval shrinks to a point.
    joins.last().map_or(f64::NAN, |&t| libm::exp(t))
}
