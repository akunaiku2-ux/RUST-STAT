//! Risk difference, risk ratio and odds ratio of two independent groups, with their intervals.

use stat_math::distribution::{Continuous, Normal};
use stat_math::root::find_root;
use stat_report::Words;

use super::exact::{Rule, lower_limit};
use crate::frame::w;
use crate::proportion::Interval;

/// Events and cases in two independent groups. Weighted counts may have fractions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TwoGroups {
    pub events1: f64,
    pub cases1: f64,
    pub events2: f64,
    pub cases2: f64,
}

/// Interval for the difference of two risks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DifferenceInterval {
    /// Combines the Wilson limits of both risks (Newcombe 1998).
    Newcombe,
    /// Inverts the score test, with variance factor `N / (N - 1)`.
    MiettinenNurminen,
    /// The Wald formula after adding one event and one other case to each group.
    AgrestiCaffo,
    Wald,
}

/// Interval for the ratio of two risks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RatioInterval {
    /// Inverts the score test; agrees with Pearson's chi-squared test.
    Koopman,
    /// As Koopman, with variance factor `N / (N - 1)`.
    MiettinenNurminen,
    /// The Wald interval of the logarithm.
    Katz,
}

/// Interval for the odds ratio.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OddsInterval {
    /// Inverts the two-sided mid-p test that orders tables by probability.
    BaptistaPikeMidP,
    /// The same with the exact p-value; the coverage is never below the level.
    BaptistaPike,
    /// Inverts two one-sided mid-p tests.
    MidP,
    /// Inverts two one-sided exact tests ("exact" in most programs).
    Exact,
    /// The Wald interval of the logarithm after adding 1/2 to every cell.
    Gart,
    /// The Wald interval of the logarithm.
    Woolf,
    /// Inverts the score test. This is Cornfield's approximation without continuity correction.
    Cornfield,
    /// As Cornfield, with variance factor `N / (N - 1)`.
    MiettinenNurminen,
}

pub(super) const DIFFERENCES: [DifferenceInterval; 4] = [
    DifferenceInterval::Newcombe,
    DifferenceInterval::MiettinenNurminen,
    DifferenceInterval::AgrestiCaffo,
    DifferenceInterval::Wald,
];

pub(super) const RATIOS: [RatioInterval; 3] = [
    RatioInterval::Koopman,
    RatioInterval::MiettinenNurminen,
    RatioInterval::Katz,
];

pub(super) const ODDS: [OddsInterval; 8] = [
    OddsInterval::BaptistaPikeMidP,
    OddsInterval::BaptistaPike,
    OddsInterval::MidP,
    OddsInterval::Exact,
    OddsInterval::Gart,
    OddsInterval::Woolf,
    OddsInterval::Cornfield,
    OddsInterval::MiettinenNurminen,
];

const NONE: (f64, f64) = (f64::NAN, f64::NAN);

fn normal_point(outside: f64) -> f64 {
    Normal::standard().upper_quantile(outside / 2.0)
}

/// `count / p`, where an outcome that did not occur adds nothing.
fn part(count: f64, p: f64) -> f64 {
    if count == 0.0 { 0.0 } else { count / p }
}

/// The point between `low` and `high` where a falling function passes zero, or the end next to it.
fn falling_root(f: impl Fn(f64) -> f64, mut low: f64, mut high: f64) -> f64 {
    loop {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            return middle;
        }
        if f(middle) > 0.0 {
            low = middle;
        } else {
            high = middle;
        }
    }
}

/// Limits from a function for the lower one: exchanging the groups inverts a ratio.
fn inverted(groups: TwoGroups, lower: impl Fn(TwoGroups) -> f64) -> (f64, f64) {
    (lower(groups), 1.0 / lower(groups.swapped()))
}

impl TwoGroups {
    fn valid(&self, outside: f64) -> bool {
        let group = |events: f64, cases: f64| {
            cases > 0.0 && cases.is_finite() && (0.0..=cases).contains(&events)
        };
        group(self.events1, self.cases1)
            && group(self.events2, self.cases2)
            && outside > 0.0
            && outside < 1.0
    }

    fn swapped(self) -> Self {
        Self {
            events1: self.events2,
            cases1: self.cases2,
            events2: self.events1,
            cases2: self.cases1,
        }
    }

    fn counts(&self) -> [f64; 4] {
        [self.events1, self.cases1, self.events2, self.cases2]
    }

    fn risks(&self) -> (f64, f64) {
        (self.events1 / self.cases1, self.events2 / self.cases2)
    }

    /// Risk of the first group minus that of the second.
    pub fn difference(&self) -> f64 {
        let (risk1, risk2) = self.risks();
        risk1 - risk2
    }

    /// Risk of the first group divided by that of the second.
    pub fn ratio(&self) -> f64 {
        let (risk1, risk2) = self.risks();
        risk1 / risk2
    }

    /// Odds of the first group divided by those of the second.
    pub fn odds_ratio(&self) -> f64 {
        self.events1 * (self.cases2 - self.events2) / ((self.cases1 - self.events1) * self.events2)
    }

    /// `N / (N - 1)`.
    fn correction(&self) -> f64 {
        let n = self.cases1 + self.cases2;
        if n > 1.0 { n / (n - 1.0) } else { f64::NAN }
    }

    /// Slope of the log-likelihood of the first or the second risk.
    fn slope1(&self, p: f64) -> f64 {
        part(self.events1, p) - part(self.cases1 - self.events1, 1.0 - p)
    }

    fn slope2(&self, p: f64) -> f64 {
        part(self.events2, p) - part(self.cases2 - self.events2, 1.0 - p)
    }

    /// Lower score limit of the difference; `scale` is the squared normal point times the variance
    /// factor.
    fn difference_limit(&self, scale: f64) -> f64 {
        let estimate = self.difference();
        if estimate <= -1.0 {
            return -1.0;
        }
        let excess = |delta: f64| {
            // The second risk with the highest likelihood when the difference is `delta`.
            let slope = |p: f64| self.slope1(p + delta) + self.slope2(p);
            let p2 = falling_root(slope, (-delta).max(0.0), (1.0 - delta).min(1.0));
            let p1 = (p2 + delta).clamp(0.0, 1.0);
            let variance = p1 * (1.0 - p1) / self.cases1 + p2 * (1.0 - p2) / self.cases2;
            let distance = estimate - delta;
            distance * distance - scale * variance
        };
        // At the estimate itself both terms can be zero.
        let top = (estimate - 1e-9).max(-1.0);
        find_root(excess, -1.0, top, 1e-16).unwrap_or(estimate)
    }

    /// Lower score limit of the ratio.
    fn ratio_limit(&self, scale: f64) -> f64 {
        if self.events1 == 0.0 {
            return if self.events2 == 0.0 { f64::NAN } else { 0.0 };
        }
        let (risk1, risk2) = self.risks();
        let excess = |ratio: f64| {
            // The second risk with the highest likelihood when the ratio of the risks is `ratio`.
            let slope = |p: f64| ratio * self.slope1(ratio * p) + self.slope2(p);
            let p2 = falling_root(slope, 0.0, (1.0 / ratio).min(1.0));
            let p1 = (ratio * p2).min(1.0);
            let variance =
                p1 * (1.0 - p1) / self.cases1 + ratio * p2 * (ratio * (1.0 - p2)) / self.cases2;
            let distance = risk1 - ratio * risk2;
            distance * distance - scale * variance
        };
        let mut top = self.ratio() * (1.0 - 1e-9);
        if !top.is_finite() {
            top = 1.0;
            while excess(top) > 0.0 && top < 1e300 {
                top *= 2.0;
            }
        }
        // A ratio near zero makes the first risk zero, and the statistic positive.
        find_root(excess, f64::MIN_POSITIVE, top, 0.0).unwrap_or(f64::NAN)
    }

    /// Lower score limit of the odds ratio, by way of the expected number of events in the first
    /// group.
    fn odds_limit(&self, scale: f64) -> f64 {
        let events = self.events1 + self.events2;
        let rest = self.cases2 - events;
        if events == 0.0 || self.cases1 + rest == 0.0 {
            return f64::NAN;
        }
        let low = (-rest).max(0.0);
        if self.events1 <= low {
            return 0.0;
        }
        let excess = |a: f64| {
            let distance = self.events1 - a;
            if distance == 0.0 {
                return -scale;
            }
            let cells = [a, self.cases1 - a, events - a, rest + a];
            let information: f64 = cells.iter().map(|cell| 1.0 / cell).sum();
            distance * distance * information - scale
        };
        find_root(excess, low, self.events1, 0.0).map_or(f64::NAN, |a| {
            a * (rest + a) / ((self.cases1 - a) * (events - a))
        })
    }

    /// Wald limits of the logarithm of the odds ratio after adding a number to every cell.
    fn logit_limits(&self, added: f64, outside: f64) -> (f64, f64) {
        let [x1, n1, x2, n2] = self.counts();
        let [a, b, c, d] = [x1, n1 - x1, x2, n2 - x2].map(|cell| cell + added);
        if [a, b, c, d].contains(&0.0) {
            return NONE;
        }
        let centre = libm::log(a / b) - libm::log(c / d);
        let reach = normal_point(outside) * (1.0 / a + 1.0 / b + 1.0 / c + 1.0 / d).sqrt();
        (libm::exp(centre - reach), libm::exp(centre + reach))
    }
}

impl DifferenceInterval {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Newcombe => "newcombe",
            Self::MiettinenNurminen => "miettinen_nurminen",
            Self::AgrestiCaffo => "agresti_caffo",
            Self::Wald => "wald",
        }
    }

    pub(super) fn name(self) -> Words {
        match self {
            Self::Newcombe => w("Newcombe", "Newcombe"),
            Self::MiettinenNurminen => w("Miettinen-Nurminen", "Miettinen-Nurminen"),
            Self::AgrestiCaffo => w("Agresti-Caffo", "Agresti-Caffo"),
            Self::Wald => w("Wald", "Wald"),
        }
    }

    /// The limits; `outside` is the probability that the interval may miss. `NaN` for impossible
    /// counts.
    pub fn limits(self, groups: TwoGroups, outside: f64) -> (f64, f64) {
        if !groups.valid(outside) {
            return NONE;
        }
        let z = normal_point(outside);
        let wald = |[x1, n1, x2, n2]: [f64; 4]| {
            let (risk1, risk2) = (x1 / n1, x2 / n2);
            let variance = risk1 * ((n1 - x1) / n1) / n1 + risk2 * ((n2 - x2) / n2) / n2;
            let reach = z * variance.sqrt();
            let centre = risk1 - risk2;
            ((centre - reach).max(-1.0), (centre + reach).min(1.0))
        };
        match self {
            Self::Newcombe => {
                let limits = |events, cases| Interval::Wilson.limits(events, cases, outside);
                let (low1, high1) = limits(groups.events1, groups.cases1);
                let (low2, high2) = limits(groups.events2, groups.cases2);
                let (risk1, risk2) = groups.risks();
                (
                    risk1 - risk2 - libm::hypot(risk1 - low1, high2 - risk2),
                    risk1 - risk2 + libm::hypot(high1 - risk1, risk2 - low2),
                )
            }
            Self::MiettinenNurminen => {
                let scale = z * z * groups.correction();
                let high = -groups.swapped().difference_limit(scale);
                (groups.difference_limit(scale), high)
            }
            Self::AgrestiCaffo => {
                let [x1, n1, x2, n2] = groups.counts();
                wald([x1 + 1.0, n1 + 2.0, x2 + 1.0, n2 + 2.0])
            }
            Self::Wald => wald(groups.counts()),
        }
    }
}

impl RatioInterval {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::Koopman => "koopman",
            Self::MiettinenNurminen => "miettinen_nurminen",
            Self::Katz => "katz",
        }
    }

    pub(super) fn name(self) -> Words {
        match self {
            Self::Koopman => w("Koopman (skor)", "Koopman (score)"),
            Self::MiettinenNurminen => w("Miettinen-Nurminen", "Miettinen-Nurminen"),
            Self::Katz => w("Katz (log)", "Katz (log)"),
        }
    }

    /// The limits; `NaN` where the interval does not exist, infinite when the second group has no
    /// events.
    pub fn limits(self, groups: TwoGroups, outside: f64) -> (f64, f64) {
        if !groups.valid(outside) {
            return NONE;
        }
        let z = normal_point(outside);
        match self {
            Self::Koopman => inverted(groups, |g| g.ratio_limit(z * z)),
            Self::MiettinenNurminen => {
                let scale = z * z * groups.correction();
                inverted(groups, |g| g.ratio_limit(scale))
            }
            Self::Katz => {
                let [x1, n1, x2, n2] = groups.counts();
                if x1 == 0.0 || x2 == 0.0 {
                    return NONE;
                }
                let variance = (n1 - x1) / (n1 * x1) + (n2 - x2) / (n2 * x2);
                let factor = libm::exp(z * variance.sqrt());
                (groups.ratio() / factor, groups.ratio() * factor)
            }
        }
    }
}

impl OddsInterval {
    pub(super) fn key(self) -> &'static str {
        match self {
            Self::BaptistaPikeMidP => "baptista_pike_mid_p",
            Self::BaptistaPike => "baptista_pike",
            Self::MidP => "mid_p",
            Self::Exact => "exact",
            Self::Gart => "gart",
            Self::Woolf => "woolf",
            Self::Cornfield => "cornfield",
            Self::MiettinenNurminen => "miettinen_nurminen",
        }
    }

    pub(super) fn name(self) -> Words {
        match self {
            Self::BaptistaPikeMidP => w("Baptista-Pike, mid-p", "Baptista-Pike, mid-p"),
            Self::BaptistaPike => w("Baptista-Pike, eksak", "Baptista-Pike, exact"),
            Self::MidP => w("Bersyarat, mid-p", "Conditional, mid-p"),
            Self::Exact => w("Bersyarat, eksak", "Conditional, exact"),
            Self::Gart => w("Gart (logit + 0,5)", "Gart (logit + 0.5)"),
            Self::Woolf => w("Woolf (logit)", "Woolf (logit)"),
            Self::Cornfield => w("Cornfield (skor)", "Cornfield (score)"),
            Self::MiettinenNurminen => w("Miettinen-Nurminen", "Miettinen-Nurminen"),
        }
    }

    /// The limits; `NaN` where the interval does not exist. The exact and mid-p intervals need whole
    /// numbers.
    pub fn limits(self, groups: TwoGroups, outside: f64) -> (f64, f64) {
        if !groups.valid(outside) {
            return NONE;
        }
        let events = groups.events1 + groups.events2;
        let exact = |rule, mid_p| {
            if events == 0.0 || events == groups.cases1 + groups.cases2 {
                return NONE;
            }
            inverted(groups, |g| lower_limit(g.counts(), outside, rule, mid_p))
        };
        let score = |factor: f64| {
            let z = normal_point(outside);
            inverted(groups, |g| g.odds_limit(z * z * factor))
        };
        match self {
            Self::BaptistaPikeMidP => exact(Rule::Ordered, true),
            Self::BaptistaPike => exact(Rule::Ordered, false),
            Self::MidP => exact(Rule::Tails, true),
            Self::Exact => exact(Rule::Tails, false),
            Self::Gart => groups.logit_limits(0.5, outside),
            Self::Woolf => groups.logit_limits(0.0, outside),
            Self::Cornfield => score(1.0),
            Self::MiettinenNurminen => score(groups.correction()),
        }
    }
}
