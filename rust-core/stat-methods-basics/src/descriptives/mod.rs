//! `general.descriptives`. Specification: `docs/literature/descriptives.md`.

pub(crate) mod chart;
pub(crate) mod explore;
mod frequencies;
mod kernel_density;
mod outlier_screening;
pub mod proportion;
mod robust_location;
mod summary;
mod weighted_statistics;

use stat_contract::{
    EngineError, ErrorCode, Issue, MethodRequest, OptionSpec, Profile, Reference, Table,
    ValidationReport,
};
use stat_data::method::MethodRegistry;
use stat_math::distribution::{Continuous, StudentT};
use stat_report::{Cell, Column, TableBuilder, Words, decimals_for};

use crate::frame::{Values, alpha, w};
use crate::sample::{Moments, QuantileRule, Sample, kurtosis_se, skewness_se};

pub(crate) fn register(registry: &mut MethodRegistry) {
    registry.register(summary::Summary);
    registry.register(explore::Explore);
    registry.register(frequencies::Frequencies);
    registry.register(proportion::ProportionIntervals);
    registry.register(robust_location::RobustLocation);
    registry.register(outlier_screening::OutlierScreening);
    registry.register(kernel_density::KernelDensity);
    registry.register(weighted_statistics::WeightedStatistics);
}

const PROFILES: [Profile; 3] = [Profile::Neutral, Profile::Spss, Profile::Stata];

/// One row of the tables: a variable in one group.
pub(crate) struct Unit {
    /// Split values, variable and group.
    pub lead: Vec<Cell>,
    /// The same in one text, for charts.
    pub name: Words,
    pub values: Values,
    pub sample: Sample,
    pub moments: Moments,
}

impl Unit {
    pub fn new(lead: Vec<Cell>, name: Words, values: Values) -> Self {
        let sample = values.sample();
        let moments = sample.moments();
        Self {
            lead,
            name,
            values,
            sample,
            moments,
        }
    }

    /// Why a statistic that needs at least this many cases and variation does not exist.
    pub fn reason(&self, cases: &'static str, cases_id: &'static str) -> Words {
        if self.sample.values().is_empty() {
            no_values()
        } else if self.sample.is_constant() && self.moments.n > 1.0 {
            w("semua nilai sama", "all values are equal")
        } else {
            Words::new(
                format!("diperlukan sedikitnya {cases_id} kasus"),
                format!("at least {cases} cases are needed"),
            )
        }
    }
}

pub(crate) fn no_values() -> Words {
    w("tidak ada nilai", "there are no values")
}

/// A table with one row for each unit, which starts with the lead columns.
pub(crate) fn table(id: &str, title: Words, lead: &[Column]) -> TableBuilder {
    lead.iter()
        .cloned()
        .fold(TableBuilder::new(id, title), TableBuilder::column)
}

/// Decimals for quantities on the scale of the variables.
pub(crate) fn scale_decimals(units: &[Unit]) -> u32 {
    decimals_for(units.iter().map(|unit| unit.moments.sd))
}

fn summary_table(units: &[Unit], lead: &[Column]) -> Table {
    let decimals = scale_decimals(units);
    let num = |key, id, en| Column::num(key, w(id, en), decimals);
    let mut builder = table("summary", w("Ringkasan", "Summary"), lead)
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(num("mean", "Rata-rata", "Mean"))
        .column(num("sd", "Simpangan baku", "Std. deviation"))
        .column(Column::num(
            "variance",
            w("Varians", "Variance"),
            decimals_for(units.iter().map(|unit| unit.moments.variance)),
        ))
        .column(num("min", "Minimum", "Minimum"))
        .column(num("max", "Maksimum", "Maximum"))
        .column(num("range", "Rentang", "Range"))
        .column(num("sum", "Jumlah", "Sum"));
    for unit in units {
        let (moments, sample) = (&unit.moments, &unit.sample);
        let two = || unit.reason("two", "dua");
        let empty = no_values();
        let mut row = unit.lead.clone();
        row.extend([
            Cell::Number(moments.n),
            Cell::Number(unit.values.missing),
            Cell::or(moments.mean, &empty),
            Cell::or(moments.sd, &two()),
            Cell::or(moments.variance, &two()),
            Cell::or(sample.min(), &empty),
            Cell::or(sample.max(), &empty),
            Cell::or(sample.max() - sample.min(), &empty),
            if sample.values().is_empty() {
                Cell::Undefined(empty)
            } else {
                Cell::Number(moments.sum)
            },
        ]);
        builder.row(row);
    }
    builder.build()
}

/// Limits of a mean from Student's t distribution.
pub(crate) fn t_limits(mean: f64, se: f64, df: f64, level: f64) -> (f64, f64) {
    let Ok(t) = StudentT::new(df) else {
        return (f64::NAN, f64::NAN);
    };
    let reach = t.upper_quantile(alpha(level) / 2.0) * se;
    (mean - reach, mean + reach)
}

pub(crate) fn limit_columns(level: f64, decimals: u32) -> [Column; 2] {
    [
        Column::num(
            "ci_lower",
            Words::new(
                format!("IK {level}% bawah"),
                format!("{level}% CI, lower limit"),
            ),
            decimals,
        ),
        Column::num(
            "ci_upper",
            Words::new(
                format!("IK {level}% atas"),
                format!("{level}% CI, upper limit"),
            ),
            decimals,
        ),
    ]
}

fn interval_table(units: &[Unit], lead: &[Column], level: f64) -> Table {
    let decimals = decimals_for(units.iter().map(|unit| unit.moments.se()));
    let title = w(
        "Interval kepercayaan rata-rata",
        "Confidence interval of the mean",
    );
    let [lower, upper] = limit_columns(level, decimals);
    let mut builder = table("mean_interval", title, lead)
        .column(Column::num("mean", w("Rata-rata", "Mean"), decimals))
        .column(Column::num("se", w("Galat baku", "Std. error"), decimals))
        .column(lower)
        .column(upper);
    for unit in units {
        let moments = &unit.moments;
        let (low, high) = t_limits(moments.mean, moments.se(), moments.n - 1.0, level);
        let two = unit.reason("two", "dua");
        let mut row = unit.lead.clone();
        row.extend([
            Cell::or(moments.mean, &no_values()),
            Cell::or(moments.se(), &two),
            Cell::or(low, &two),
            Cell::or(high, &two),
        ]);
        builder.row(row);
    }
    builder.build()
}

fn shape_option() -> OptionSpec {
    OptionSpec::choice(
        "shape",
        "Kemencengan dan kurtosis",
        "Skewness and kurtosis",
        &["adjusted", "moment"],
        "adjusted",
    )
    .with_default_for(Profile::Stata, "moment")
    .advanced()
}

fn shape_table(units: &[Unit], lead: &[Column], request: &MethodRequest) -> Table {
    let adjusted = request.option_str("shape") != Some("moment");
    let num = |key, label| Column::num(key, label, 2);
    let error = || w("Galat baku", "Std. error");
    let kurtosis = if adjusted {
        w("Kurtosis berlebih", "Excess kurtosis")
    } else {
        w("Kurtosis", "Kurtosis")
    };
    let mut builder = table("shape", w("Bentuk distribusi", "Shape"), lead)
        .column(num("skewness", w("Kemencengan", "Skewness")))
        .column(num("skewness_se", error()))
        .column(num("kurtosis", kurtosis))
        .column(num("kurtosis_se", error()));
    builder.note(if adjusted {
        w(
            "Statistik G1 dan G2 dengan koreksi sampel kecil; keduanya nol untuk distribusi normal.",
            "Statistics G1 and G2 with small-sample correction; both are zero for a normal distribution.",
        )
    } else {
        w(
            "Rasio momen dengan pembagi n; kurtosis distribusi normal adalah 3.",
            "Moment ratios with divisor n; the kurtosis of a normal distribution is 3.",
        )
    });
    builder.note(w(
        "Galat baku berlaku untuk sampel dari distribusi normal.",
        "The standard errors hold for samples from a normal distribution.",
    ));
    for unit in units {
        let n = unit.moments.n;
        let (skewness, kurtosis) = if adjusted {
            (unit.moments.skewness(), unit.moments.excess_kurtosis())
        } else {
            (unit.moments.g1, unit.moments.b2)
        };
        // The moment ratios are linear in G1 and G2.
        let (by3, by4) = if adjusted {
            (1.0, 1.0)
        } else {
            (
                (n - 2.0) / (n * (n - 1.0)).sqrt(),
                (n - 2.0) * (n - 3.0) / ((n - 1.0) * (n + 1.0)),
            )
        };
        let constant = unit.sample.is_constant();
        let error = |se: f64| if constant { f64::NAN } else { se };
        let three = unit.reason("three", "tiga");
        let four = unit.reason("four", "empat");
        let mut row = unit.lead.clone();
        row.extend([
            Cell::or(skewness, &three),
            Cell::or(error(skewness_se(n) * by3), &three),
            Cell::or(kurtosis, &four),
            Cell::or(error(kurtosis_se(n) * by4), &four),
        ]);
        builder.row(row);
    }
    builder.build()
}

fn rule_option() -> OptionSpec {
    OptionSpec::choice(
        "quantile_rule",
        "Aturan persentil",
        "Percentile rule",
        &["type_2", "type_6", "type_7", "type_8"],
        "type_8",
    )
    .with_default_for(Profile::Spss, "type_6")
    .with_default_for(Profile::Stata, "type_2")
    .advanced()
}

fn rule(request: &MethodRequest) -> QuantileRule {
    match request.option_str("quantile_rule") {
        Some("type_2") => QuantileRule::Averaged,
        Some("type_6") => QuantileRule::Weibull,
        Some("type_7") => QuantileRule::Linear,
        _ => QuantileRule::MedianUnbiased,
    }
}

fn rule_note(rule: QuantileRule) -> Words {
    let (number, position) = match rule {
        QuantileRule::Averaged => (2, None),
        QuantileRule::Weibull => (6, Some("(n + 1)p")),
        QuantileRule::Linear => (7, Some("(n - 1)p + 1")),
        QuantileRule::MedianUnbiased => (8, Some("(n + 1/3)p + 1/3")),
    };
    match position {
        Some(position) => Words::new(
            format!("Persentil tipe {number} menurut Hyndman dan Fan, posisi {position}."),
            format!("Percentiles of type {number} of Hyndman and Fan, position {position}."),
        ),
        None => Words::new(
            format!("Persentil tipe {number} menurut Hyndman dan Fan, rata-rata pada lompatan."),
            format!("Percentiles of type {number} of Hyndman and Fan, averaged at jumps."),
        ),
    }
}

fn percentiles_option(default: &str) -> OptionSpec {
    OptionSpec::text("percentiles", "Persentil", "Percentiles", default)
}

/// The percentiles of the option in ascending order, without repetition.
fn percentiles(request: &MethodRequest) -> Result<Vec<f64>, EngineError> {
    let text = request.option_str("percentiles").unwrap_or_default();
    let mut found = Vec::new();
    let parts = text.split(|c: char| c == ',' || c == ';' || c.is_whitespace());
    for part in parts.filter(|part| !part.is_empty()) {
        match part.parse::<f64>() {
            Ok(p) if p > 0.0 && p < 100.0 => found.push(p),
            _ => {
                return Err(EngineError::new(
                    ErrorCode::InvalidRequest,
                    format!(
                        "\"{part}\" bukan persentil. Tulis angka di antara 0 dan 100 yang dipisahkan \
                         koma, dengan titik untuk desimal."
                    ),
                    format!(
                        "\"{part}\" is not a percentile. Write numbers between 0 and 100 separated by \
                         commas, with a point for decimals."
                    ),
                ));
            }
        }
    }
    found.sort_unstable_by(f64::total_cmp);
    found.dedup();
    if found.len() > 100 {
        return Err(EngineError::new(
            ErrorCode::InvalidRequest,
            "Paling banyak 100 persentil.",
            "At most 100 percentiles are possible.",
        ));
    }
    Ok(found)
}

/// Adds the mistakes of the percentile option to a report.
fn check_percentiles(request: &MethodRequest, report: &mut ValidationReport) {
    if let Err(error) = percentiles(request) {
        report.push(Issue::error(error.code, error.message_id, error.message_en));
    }
}

fn percentile_table(
    units: &[Unit],
    lead: &[Column],
    percents: &[f64],
    rule: QuantileRule,
) -> Table {
    let decimals = scale_decimals(units);
    let builder = table("percentiles", w("Persentil", "Percentiles"), lead);
    let mut builder = percents.iter().fold(builder, |builder, percent| {
        let key = format!("p{percent}").replace('.', "_");
        builder.column(Column::num(
            &key,
            Words::same(&format!("P{percent}")),
            decimals,
        ))
    });
    builder.note(rule_note(rule));
    for unit in units {
        let mut row = unit.lead.clone();
        let cells = percents
            .iter()
            .map(|&percent| Cell::or(unit.sample.percentile(percent, rule), &no_values()));
        row.extend(cells);
        builder.row(row);
    }
    builder.build()
}

fn joanes_gill() -> Reference {
    Reference::new(
        "joanes_gill_1998",
        "Joanes, D. N., & Gill, C. A. (1998). Comparing measures of sample skewness and kurtosis. \
         Journal of the Royal Statistical Society: Series D, 47(1), 183-189.",
        "Definisi G1, G2, dan rasio momen.",
        "Definitions of G1, G2 and the moment ratios.",
    )
    .with_doi("10.1111/1467-9884.00122")
    .verified()
}

fn hyndman_fan() -> Reference {
    Reference::new(
        "hyndman_fan_1996",
        "Hyndman, R. J., & Fan, Y. (1996). Sample quantiles in statistical packages. The American \
         Statistician, 50(4), 361-365.",
        "Jenis-jenis persentil dan anjuran tipe 8.",
        "The types of percentiles and the recommendation of type 8.",
    )
    .with_doi("10.1080/00031305.1996.10473566")
    .verified()
}
