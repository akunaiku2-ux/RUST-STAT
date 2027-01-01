//! `general.ttest`. Specification: `docs/literature/ttest.md`.

mod exact_binomial;
mod hotelling_t2;
mod independent;
pub mod means;
mod one_proportion_z;
mod one_sample;
mod paired;
mod proportions;
pub mod standardized;

use stat_contract::{MethodDescriptor, MethodRequest, OptionSpec, Profile, Reference};
use stat_data::method::MethodRegistry;
use stat_report::{Cell, Column, TableBuilder, Words};

use crate::comparison::charts_option;
use crate::descriptives::{Unit, limit_columns};
use crate::frame::{alpha, level, level_option, missing_option, w};
use means::{Alternative, Contrast, Group};
use standardized::Effect;

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(one_sample::OneSample);
    registry.register(independent::Independent);
    registry.register(paired::Paired);
    registry.register(independent::EquivalenceTost);
    registry.register(independent::TwoProportionsZ);
    registry.register(independent::VarianceRatio);
    registry.register(one_proportion_z::OneProportionZ);
    registry.register(exact_binomial::ExactBinomialTest);
    registry.register(hotelling_t2::HotellingT2);
}

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// The most groups or pairs with charts.
const CHARTS: usize = 12;

/// The alternative and the confidence level, first among the options.
fn first_options(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_option(OptionSpec::choice(
            "alternative",
            "Hipotesis alternatif",
            "Alternative hypothesis",
            &["two_sided", "less", "greater"],
            "two_sided",
        ))
        .with_option(level_option())
}

/// Missing values and charts, last among the options.
fn last_options(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_option(missing_option("pairwise"))
        .with_option(charts_option())
}

/// What the request asks of every test.
#[derive(Clone, Copy)]
struct Plan {
    null: f64,
    alternative: Alternative,
    level: f64,
    alpha: f64,
}

impl Plan {
    fn new(request: &MethodRequest, null: &str) -> Self {
        let level = level(request);
        Self {
            null: request.option_f64(null).unwrap_or(0.0),
            alternative: match request.option_str("alternative") {
                Some("less") => Alternative::Less,
                Some("greater") => Alternative::Greater,
                _ => Alternative::TwoSided,
            },
            level,
            alpha: alpha(level),
        }
    }

    /// Adds the estimate, its interval and the test to a table; `line` fills them.
    fn columns(&self, table: TableBuilder, estimate: Words, decimals: u32) -> TableBuilder {
        let [lower, upper] = limit_columns(self.level, decimals);
        let mut table = table
            .column(Column::num("estimate", estimate, decimals))
            .column(Column::num("se", w("Galat baku", "Std. error"), decimals))
            .column(lower)
            .column(upper)
            .column(Column::num("t", w("t", "t"), 3))
            .column(Column::num("df", w("db", "df"), 2))
            .column(Column::p("p", w("p", "p")));
        let null = self.null;
        table.note(match self.alternative {
            Alternative::TwoSided => Words::new(
                format!("p untuk hipotesis alternatif: tidak sama dengan {null}."),
                format!("p is for the alternative: not equal to {null}."),
            ),
            Alternative::Less => Words::new(
                format!(
                    "p untuk hipotesis alternatif: lebih kecil dari {null}. Intervalnya satu sisi."
                ),
                format!("p is for the alternative: less than {null}. The interval is one-sided."),
            ),
            Alternative::Greater => Words::new(
                format!(
                    "p untuk hipotesis alternatif: lebih besar dari {null}. Intervalnya satu sisi."
                ),
                format!(
                    "p is for the alternative: greater than {null}. The interval is one-sided."
                ),
            ),
        });
        table
    }

    /// `reason` explains why there is no test.
    fn line(&self, contrast: &Contrast, reason: &Words) -> [Cell; 7] {
        let (lower, upper) = contrast.limits(self.alternative, self.alpha);
        let t = contrast.t(self.null);
        let if_tested = |value: f64| Cell::or(if t.is_nan() { t } else { value }, reason);
        let limit = |value: f64| {
            if value.is_infinite() {
                Cell::Undefined(w(
                    "interval satu sisi tidak memiliki batas di sisi ini",
                    "a one-sided interval has no limit on this side",
                ))
            } else {
                Cell::or(value, reason)
            }
        };
        [
            Cell::or(contrast.difference, reason),
            if_tested(contrast.se),
            limit(lower),
            limit(upper),
            Cell::or(t, reason),
            if_tested(contrast.df),
            Cell::or(contrast.p(self.null, self.alternative), reason),
        ]
    }

    /// Adds the columns of the standardised differences to a table; `effect` fills them.
    fn effect_columns(&self, table: TableBuilder, decimals: u32) -> TableBuilder {
        let [lower, upper] = limit_columns(self.level, 3);
        let mut table = table
            .column(Column::text("measure", w("Ukuran", "Measure")))
            .column(Column::num("unit", w("Pembagi", "Standardizer"), decimals))
            .column(Column::num("estimate", w("Taksiran", "Estimate"), 3))
            .column(lower)
            .column(upper);
        if self.alternative != Alternative::TwoSided {
            table.note(w(
                "Interval ukuran efek selalu dua sisi.",
                "The intervals of the effect sizes are always two-sided.",
            ));
        }
        table
    }
}

/// One line of the standardised differences.
fn effect_line(name: Words, effect: &Effect, reason: &Words) -> [Cell; 5] {
    [
        name.into(),
        if effect.unit > 0.0 {
            Cell::or(effect.unit, reason)
        } else {
            Cell::Undefined(reason.clone())
        },
        Cell::or(effect.value, reason),
        Cell::or(effect.lower, reason),
        Cell::or(effect.upper, reason),
    ]
}

/// Size, mean and variance. Variation at the level of rounding, for values up to `largest`, counts
/// as none.
fn summary(unit: &Unit, largest: f64) -> Group {
    let moments = &unit.moments;
    let rounding = moments.sd <= 16.0 * f64::EPSILON * largest;
    Group {
        n: moments.n,
        mean: moments.mean,
        variance: if rounding { 0.0 } else { moments.variance },
    }
}

fn largest(values: &[f64]) -> f64 {
    values.iter().fold(0.0, |largest, x| x.abs().max(largest))
}

/// Why the mean of these cases has no test.
fn no_test(unit: &Unit) -> Words {
    if unit.moments.n > 1.0 && !unit.sample.is_constant() {
        w(
            "nilainya hanya berbeda karena pembulatan",
            "the values differ only by rounding",
        )
    } else {
        unit.reason("two", "dua")
    }
}

/// Why a corrected effect size does not exist.
fn no_correction(unit: &Unit) -> Words {
    if unit.moments.n > 1.0 && unit.moments.n <= 2.0 && !unit.sample.is_constant() {
        w(
            "koreksi bias memerlukan lebih dari dua kasus",
            "the correction for bias needs more than two cases",
        )
    } else {
        no_test(unit)
    }
}

fn hedges() -> Reference {
    Reference::new(
        "hedges_1981",
        "Hedges, L. V. (1981). Distribution theory for Glass's estimator of effect size and related \
         estimators. Journal of Educational Statistics, 6(2), 107-128.",
        "Koreksi bias dan distribusi ukuran efek.",
        "Correction for bias and distribution of the effect sizes.",
    )
    .with_doi("10.3102/10769986006002107")
    .verified()
}

fn cumming_finch() -> Reference {
    Reference::new(
        "cumming_finch_2001",
        "Cumming, G., & Finch, S. (2001). A primer on the understanding, use, and calculation of \
         confidence intervals that are based on central and noncentral distributions. Educational \
         and Psychological Measurement, 61(4), 532-574.",
        "Interval ukuran efek dari distribusi t nonsentral.",
        "Intervals of effect sizes from the noncentral t distribution.",
    )
    .with_doi("10.1177/0013164401614002")
    .verified()
}
