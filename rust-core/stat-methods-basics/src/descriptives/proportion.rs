//! `general.descriptives.proportion_confidence_intervals`: confidence intervals for binomial
//! proportions.

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult, OptionSpec,
    Profile, Reference, Scalar, Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_data::{Categorical, ColumnView};
use stat_math::distribution::{Beta, Continuous, Normal};
use stat_report::{Cell, Column, Words, decimals_for};

use super::{PROFILES, limit_columns, no_values, table};
use crate::frame::{
    alpha, groups, level, level_name, level_option, result_of, scalar, split_cells, split_columns,
    unknown, variable, w,
};

const SLOT: &str = "variables";

/// The most categories of a variable when each one gets an interval.
const CATEGORIES: usize = 200;

/// A confidence interval for a proportion.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Interval {
    /// Inverts the score test (Wilson 1927).
    Wilson,
    /// Equal-tailed interval of the posterior from Jeffreys' prior.
    Jeffreys,
    /// The Wald formula around the centre of the Wilson interval.
    AgrestiCoull,
    /// Inverts two binomial tests ("exact"); its coverage is never below the level.
    ClopperPearson,
    /// The textbook interval, whose coverage can be far below the level.
    Wald,
}

const INTERVALS: [Interval; 5] = [
    Interval::Wilson,
    Interval::Jeffreys,
    Interval::AgrestiCoull,
    Interval::ClopperPearson,
    Interval::Wald,
];

impl Interval {
    fn key(self) -> &'static str {
        match self {
            Self::Wilson => "wilson",
            Self::Jeffreys => "jeffreys",
            Self::AgrestiCoull => "agresti_coull",
            Self::ClopperPearson => "clopper_pearson",
            Self::Wald => "wald",
        }
    }

    fn name(self) -> Words {
        match self {
            Self::Wilson => w("Wilson", "Wilson"),
            Self::Jeffreys => w("Jeffreys", "Jeffreys"),
            Self::AgrestiCoull => w("Agresti-Coull", "Agresti-Coull"),
            Self::ClopperPearson => w("Clopper-Pearson (eksak)", "Clopper-Pearson (exact)"),
            Self::Wald => w("Wald", "Wald"),
        }
    }

    /// The limits for `count` successes in `n` cases. `outside` is the probability that the interval
    /// may miss, 0.05 for a level of 95 percent.
    ///
    /// `NaN` unless `0 <= count <= n`, `n > 0` and `0 < outside < 1`. Weighted counts may have
    /// fractions.
    pub fn limits(self, count: f64, n: f64, outside: f64) -> (f64, f64) {
        if !(n > 0.0 && (0.0..=n).contains(&count) && outside > 0.0 && outside < 1.0) {
            return (f64::NAN, f64::NAN);
        }
        // The larger limit of the rarer outcome is a sum without cancellation, and the smaller one
        // follows from it; the other half of the cases is their mirror image.
        if count > n - count {
            let (low, high) = self.limits(n - count, n, outside);
            return (1.0 - high, 1.0 - low);
        }
        let half = outside / 2.0;
        let z = Normal::standard().upper_quantile(half);
        let z2 = z * z;
        let beta = |a: f64, b: f64| Beta::new(a, b).ok();
        match self {
            Self::Wilson => {
                let root = (count * (n - count) / n + z2 / 4.0).sqrt();
                let high = (count + z2 / 2.0 + z * root) / (n + z2);
                // The product of the limits is x^2 / (n (n + z^2)).
                (count * count / (n * (n + z2)) / high, high)
            }
            Self::Jeffreys => {
                let posterior = beta(count + 0.5, n - count + 0.5);
                let low = posterior.map_or(f64::NAN, |d| d.quantile(half));
                let high = posterior.map_or(f64::NAN, |d| d.upper_quantile(half));
                (if count == 0.0 { 0.0 } else { low }, high)
            }
            Self::AgrestiCoull => {
                let cases = n + z2;
                let centre = (count + z2 / 2.0) / cases;
                let reach = z * (centre * (1.0 - centre) / cases).sqrt();
                ((centre - reach).max(0.0), (centre + reach).min(1.0))
            }
            Self::ClopperPearson => {
                let low = beta(count, n - count + 1.0).map_or(0.0, |d| d.quantile(half));
                let high = beta(count + 1.0, n - count);
                (low, high.map_or(1.0, |d| d.upper_quantile(half)))
            }
            Self::Wald => {
                let share = count / n;
                let reach = z * standard_error(count, n);
                ((share - reach).max(0.0), (share + reach).min(1.0))
            }
        }
    }
}

/// Standard error of a proportion, `sqrt(p (1 - p) / n)`.
pub fn standard_error(count: f64, n: f64) -> f64 {
    (count / n * ((n - count) / n) / n).sqrt()
}

pub(crate) struct ProportionIntervals;

/// The categories that count as success, as positions in the levels of the whole variable.
fn successes(
    column: &ColumnView<'_>,
    categories: &Categorical,
    request: &MethodRequest,
) -> Result<Vec<Success>, EngineError> {
    let levels = &categories.levels;
    let at = |index: usize| Success {
        name: level_name(&levels[index]),
        level: Some(index),
    };
    let name = column.name();
    Ok(match request.option_str("success") {
        _ if levels.is_empty() => Vec::new(),
        Some("each") if levels.len() > CATEGORIES => {
            return Err(EngineError::new(
                ErrorCode::InvalidRequest,
                format!(
                    "Variabel \"{name}\" memiliki {} nilai berbeda; paling banyak {CATEGORIES}.",
                    levels.len()
                ),
                format!(
                    "Variable \"{name}\" has {} different values; at most {CATEGORIES} are possible.",
                    levels.len()
                ),
            ));
        }
        Some("each") => (0..levels.len()).map(at).collect(),
        Some("first") => vec![at(0)],
        Some("value") => {
            let wanted = request
                .option_str("success_value")
                .unwrap_or_default()
                .trim();
            let number = wanted.parse::<f64>().ok();
            let same = |value: &Scalar, label: Option<&str>| {
                let equal = match value {
                    Scalar::Number(x) => number == Some(*x),
                    Scalar::Text(text) => text.trim() == wanted,
                };
                equal || label == Some(wanted)
            };
            let found = levels
                .iter()
                .position(|level| same(&level.value, level.label.as_deref()));
            // A labelled value that does not occur has a proportion of zero.
            let mut labels = column.value_labels().iter();
            let labelled = labels.find(|(value, label)| same(value, Some(label)));
            match (found, labelled) {
                (Some(index), _) => vec![at(index)],
                (None, Some((_, label))) => vec![Success {
                    name: Words::same(label),
                    level: None,
                }],
                (None, None) => {
                    let first: Vec<String> = levels
                        .iter()
                        .take(5)
                        .map(|level| scalar(&level.value))
                        .collect();
                    let first = first.join(", ");
                    return Err(EngineError::new(
                        ErrorCode::InvalidRequest,
                        format!(
                            "Nilai \"{wanted}\" tidak ada pada \"{name}\". Contoh nilai: {first}."
                        ),
                        format!(
                            "\"{name}\" has no value \"{wanted}\". Some of its values: {first}."
                        ),
                    ));
                }
            }
        }
        _ => vec![at(levels.len() - 1)],
    })
}

struct Success {
    name: Words,
    level: Option<usize>,
}

impl Method for ProportionIntervals {
    fn descriptor(&self) -> MethodDescriptor {
        let mut choices: Vec<&str> = INTERVALS.iter().map(|interval| interval.key()).collect();
        choices.push("all");
        MethodDescriptor::new(
            "general.descriptives.proportion_confidence_intervals",
            "Interval kepercayaan proporsi",
            "Confidence intervals for proportions",
        )
        .with_description(
            "Menaksir proporsi kasus dalam suatu kategori dengan interval kepercayaan Wilson, Jeffreys, \
             Agresti-Coull, Clopper-Pearson, atau Wald.",
            "Estimates the proportion of cases in a category with a Wilson, Jeffreys, Agresti-Coull, \
             Clopper-Pearson or Wald confidence interval.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(SLOT, "Variabel", "Variables").with_count(1, None))
        .with_option(
            OptionSpec::choice("interval", "Jenis interval", "Interval", &choices, "wilson")
                .with_default_for(Profile::Spss, "all")
                .with_default_for(Profile::Stata, "clopper_pearson"),
        )
        .with_option(level_option())
        .with_option(OptionSpec::choice(
            "success",
            "Kategori yang dihitung",
            "Category to count",
            &["last", "first", "each", "value"],
            "last",
        ))
        .with_option(OptionSpec::text(
            "success_value",
            "Nilai kategori (untuk pilihan \"value\")",
            "Value of the category (for the choice \"value\")",
            "",
        ))
        .with_reference(
            Reference::new(
                "brown_cai_dasgupta_2001",
                "Brown, L. D., Cai, T. T., & DasGupta, A. (2001). Interval estimation for a binomial \
                 proportion. Statistical Science, 16(2), 101-133.",
                "Perbandingan cakupan dan anjuran interval.",
                "Comparison of coverage and recommended intervals.",
            )
            .with_doi("10.1214/ss/1009213286")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "wilson_1927",
                "Wilson, E. B. (1927). Probable inference, the law of succession, and statistical \
                 inference. Journal of the American Statistical Association, 22(158), 209-212.",
                "Interval Wilson.",
                "The Wilson interval.",
            )
            .with_doi("10.1080/01621459.1927.10502953")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "clopper_pearson_1934",
                "Clopper, C. J., & Pearson, E. S. (1934). The use of confidence or fiducial limits \
                 illustrated in the case of the binomial. Biometrika, 26(4), 404-413.",
                "Interval eksak.",
                "The exact interval.",
            )
            .with_doi("10.1093/biomet/26.4.404")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "agresti_coull_1998",
                "Agresti, A., & Coull, B. A. (1998). Approximate is better than \"exact\" for interval \
                 estimation of binomial proportions. The American Statistician, 52(2), 119-126.",
                "Interval Agresti-Coull.",
                "The Agresti-Coull interval.",
            )
            .with_doi("10.1080/00031305.1998.10480550")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "Stata manual, ci: 2 of 20, 0 of 20, 1 of 10 and 22 of 74",
                "Brown, Cai and DasGupta (2001), Table 5",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for name in request.role(SLOT) {
            let Some(column) = cx.data.column(name) else {
                continue;
            };
            let categories = column.categorical();
            let issue = match successes(&column, &categories, request) {
                Err(error) => Issue::error(error.code, error.message_id, error.message_en),
                Ok(_) if categories.levels.is_empty() => Issue::error(
                    ErrorCode::NotEnoughObs,
                    format!("Variabel \"{name}\" tidak memiliki nilai."),
                    format!("Variable \"{name}\" has no values."),
                ),
                Ok(_) if categories.levels.len() == 1 => Issue::warning(
                    "W_ONE_CATEGORY",
                    format!("Semua kasus \"{name}\" memiliki nilai yang sama."),
                    format!("All cases of \"{name}\" have the same value."),
                ),
                Ok(_) => continue,
            };
            report.push(issue.with_slot(SLOT).with_column(name));
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let level = level(request);
        let chosen = request.option_str("interval").unwrap_or("wilson");
        let intervals: Vec<Interval> = INTERVALS
            .into_iter()
            .filter(|interval| chosen == "all" || chosen == interval.key())
            .collect();
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let weighted = groups.iter().any(|group| group.weighted());
        let mut rows: Vec<(Vec<Cell>, f64, f64)> = Vec::new();
        for (index, group) in groups.iter().enumerate() {
            for name in request.role(SLOT) {
                cx.check_cancelled()?;
                cx.progress((100 * index / groups.len()) as u8, "groups");
                // The category is the same in every group, also where it does not occur.
                let whole = cx.data.column(name).ok_or_else(|| unknown(name))?;
                let categories = whole.categorical();
                let column = group.data.column(name).ok_or_else(|| unknown(name))?;
                let part = column.categorical();
                let mut counts: Vec<Vec<f64>> = vec![Vec::new(); part.levels.len()];
                for (row, code) in part.codes.iter().enumerate() {
                    if let Some(code) = code {
                        counts[*code].push(group.weight(row));
                    }
                }
                let sum = |weights: &[f64]| stat_math::summation::sum(weights);
                let counts: Vec<f64> = counts.iter().map(|weights| sum(weights)).collect();
                let n = sum(&counts);
                for success in successes(&whole, &categories, request)? {
                    let value = success.level.map(|index| &categories.levels[index].value);
                    let at = part.levels.iter().position(|l| Some(&l.value) == value);
                    let mut lead = split_cells(&group.split);
                    lead.push(Cell::Words(variable(&cx.data, name)));
                    lead.push(Cell::Words(success.name));
                    rows.push((lead, at.map_or(0.0, |index| counts[index]), n));
                }
            }
        }

        let mut lead = split_columns(&cx.data);
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        lead.push(Column::text("category", w("Kategori", "Category")));
        let errors = rows.iter().map(|(_, count, n)| standard_error(*count, *n));
        let decimals = decimals_for(errors).max(3);
        let [lower, upper] = limit_columns(level, decimals);
        let title = w(
            "Interval kepercayaan proporsi",
            "Confidence intervals for proportions",
        );
        let mut builder = table("proportions", title, &lead)
            .column(Column::int("count", w("Frekuensi", "Count")))
            .column(Column::int("n", w("N", "N")))
            .column(Column::num(
                "proportion",
                w("Proporsi", "Proportion"),
                decimals,
            ).bounded())
            .column(Column::num("se", w("Galat baku", "Std. error"), decimals).bounded())
            .column(Column::text("interval", w("Interval", "Interval")))
            .column(lower.bounded())
            .column(upper.bounded());
        if weighted {
            builder.note(w(
                "Bobot dipakai sebagai frekuensi. Untuk bobot survei, interval ini terlalu sempit.",
                "The weights are used as frequencies. For survey weights, these intervals are too narrow.",
            ));
        }
        for (lead, count, n) in rows {
            for interval in &intervals {
                let (low, high) = interval.limits(count, n, alpha(level));
                let empty = no_values();
                let mut row = lead.clone();
                row.extend([
                    count.into(),
                    n.into(),
                    Cell::or(count / n, &empty),
                    Cell::or(standard_error(count, n), &empty),
                    Cell::Words(interval.name()),
                    Cell::or(low, &empty),
                    Cell::or(high, &empty),
                ]);
                builder.row(row);
            }
        }
        result.push(builder.build());
        Ok(result)
    }
}
