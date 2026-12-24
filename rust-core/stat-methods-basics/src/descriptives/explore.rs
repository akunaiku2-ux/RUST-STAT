//! `general.descriptives.explore`: robust statistics, percentiles, extreme values and charts, for all
//! cases and within the levels of factors.

use stat_contract::{
    Chart, EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Profile, Reference, Slot, Table, ValidationReport, VerificationLevel,
};
use stat_data::DatasetView;
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, Column, Words, decimals_for};

use super::chart::{self, Boxed};
use super::{
    PROFILES, Unit, check_percentiles, hyndman_fan, interval_table, joanes_gill, limit_columns,
    no_values, percentile_table, percentiles, percentiles_option, rule, rule_note, rule_option,
    scale_decimals, shape_option, shape_table, summary_table, t_limits, table,
};
use crate::frame::{
    Group, check_numeric, groups, level, level_name, level_option, listwise, missing_option,
    numeric_slot, result_of, split_cells, split_columns, split_name, unknown, variable, w,
};

const SLOT: &str = "variables";
const FACTORS: &str = "factors";

/// The most levels of a factor.
const LEVELS: usize = 100;

/// The most units with a histogram and a Q-Q plot of their own.
const CHARTS: usize = 12;

pub(crate) struct Explore;

pub(crate) fn factor_slot() -> Slot {
    Slot::new(FACTORS, "Faktor", "Factors")
        .with_count(1, None)
        .optional()
}

/// The rows of one level of a factor, or all rows.
struct Section {
    name: Words,
    rows: Option<Vec<bool>>,
}

impl Method for Explore {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.explore",
            "Eksplorasi data",
            "Explore",
        )
        .with_description(
            "Memeriksa distribusi variabel numerik, untuk semua kasus dan menurut faktor: rata-rata \
             terpangkas, persentil, engsel Tukey, nilai ekstrem, dan grafik.",
            "Examines the distribution of numeric variables, for all cases and by factors: trimmed \
             mean, percentiles, Tukey's hinges, extreme values and charts.",
        )
        .with_profiles(&PROFILES)
        .with_slot(numeric_slot(SLOT, "Variabel terikat", "Dependent variables"))
        .with_slot(factor_slot())
        .with_option(level_option())
        .with_option(
            OptionSpec::float(
                "trim_percent",
                "Pangkasan di tiap ujung (%)",
                "Trimming at each end (%)",
                5.0,
            )
            .with_range(Some(0.0), Some(45.0)),
        )
        .with_option(percentiles_option("5, 10, 25, 50, 75, 90, 95"))
        .with_option(
            OptionSpec::integer(
                "extremes",
                "Banyaknya nilai ekstrem di tiap ujung",
                "Number of extreme values at each end",
                5,
            )
            .with_range(Some(0.0), Some(100.0)),
        )
        .with_option(OptionSpec::boolean(
            "total",
            "Sertakan semua kasus di samping faktor",
            "Include all cases besides the factors",
            true,
        ))
        .with_option(OptionSpec::boolean("charts", "Grafik", "Charts", true))
        .with_option(missing_option("pairwise").with_default_for(Profile::Spss, "listwise"))
        .with_option(rule_option())
        .with_option(shape_option())
        .with_reference(joanes_gill())
        .with_reference(hyndman_fan())
        .with_reference(
            Reference::new(
                "dixon_tukey_1968",
                "Dixon, W. J., & Tukey, J. W. (1968). Approximate behavior of the distribution of \
                 Winsorized t (Trimming/Winsorization 2). Technometrics, 10(1), 83-98.",
                "Interval rata-rata terpangkas dari jumlah kuadrat Winsor.",
                "Interval of the trimmed mean from the Winsorised sum of squares.",
            )
            .with_doi("10.1080/00401706.1968.10490537")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "frigge_1989",
                "Frigge, M., Hoaglin, D. C., & Iglewicz, B. (1989). Some implementations of the \
                 boxplot. The American Statistician, 43(1), 50-54.",
                "Perbedaan definisi kuartil dan pagar pada diagram kotak.",
                "Differences between definitions of quartiles and fences in box plots.",
            )
            .with_doi("10.1080/00031305.1989.10475612")
            .verified(),
        )
        .with_reference(
            Reference::new(
                "freedman_diaconis_1981",
                "Freedman, D., & Diaconis, P. (1981). On the histogram as a density estimator: L2 \
                 theory. Zeitschrift fur Wahrscheinlichkeitstheorie und verwandte Gebiete, 57, \
                 453-476.",
                "Lebar batang histogram.",
                "Bar width of the histogram.",
            )
            .with_doi("10.1007/BF01025868")
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "SPSS Explore output, Pindling (2007), 10 cases",
                "SAS Base 9.4 Procedures Guide, UNIVARIATE examples 4.1 and 4.11",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = check_numeric(cx, request.role(SLOT), SLOT);
        check_percentiles(request, &mut report);
        check_factors(cx, request.role(FACTORS), FACTORS, &mut report);
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let percents = percentiles(request)?;
        let rule = rule(request);
        let names = request.role(SLOT);
        let factors = request.role(FACTORS);
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        // The units of each variable, in the order of the variables.
        let mut units: Vec<Vec<Unit>> = names.iter().map(|_| Vec::new()).collect();
        for (index, group) in groups.iter().enumerate() {
            cx.progress((70 * index / groups.len()) as u8, "groups");
            let total = factors.is_empty() || request.option_bool("total") != Some(false);
            let found = group_units(cx, group, names, factors, total, listwise(request))?;
            for (units, found) in units.iter_mut().zip(found) {
                units.extend(found);
            }
        }

        let lead = lead_columns(&cx.data, !factors.is_empty());
        cx.progress(75, "tables");
        let extremes = request.option_i64("extremes").unwrap_or(5).max(0) as usize;
        let charts = request.option_bool("charts") != Some(false);
        let mut blocks: Vec<Chart> = Vec::new();
        if charts {
            let many = units.iter().map(Vec::len).sum::<usize>() > CHARTS;
            for (number, (name, units)) in names.iter().zip(&units).enumerate() {
                cx.check_cancelled()?;
                let number = number + 1;
                let label = variable(&cx.data, name);
                let all: Vec<&Unit> = units.iter().collect();
                blocks.extend(chart::boxes(&format!("box_{number}"), &label, &all));
                if many {
                    continue;
                }
                for (index, unit) in units.iter().enumerate() {
                    let id = format!("{number}_{}", index + 1);
                    let name = chart_name(&label, unit);
                    blocks.extend(chart::histogram(&format!("histogram_{id}"), &name, unit));
                    blocks.extend(chart::normal_plot(&format!("normal_{id}"), &name, unit));
                }
            }
            if many {
                result.warn(
                    "W_CHARTS_OMITTED",
                    &format!(
                        "Histogram dan plot Q-Q hanya dibuat untuk paling banyak {CHARTS} kelompok."
                    ),
                    &format!("Histograms and Q-Q plots are only made for at most {CHARTS} groups."),
                );
            }
        }
        let units: Vec<Unit> = units.into_iter().flatten().collect();
        let level = level(request);
        let trim = request.option_f64("trim_percent").unwrap_or(5.0);
        result.push(summary_table(&units, &lead));
        result.push(interval_table(&units, &lead, level));
        result.push(robust_table(&units, &lead, trim, level, request));
        result.push(shape_table(&units, &lead, request));
        if !percents.is_empty() {
            result.push(percentile_table(&units, &lead, &percents, rule));
        }
        result.push(box_table(&units, &lead));
        if extremes > 0 {
            result.push(extreme_table(&units, &lead, extremes));
        }
        for chart in blocks {
            result.push(chart);
        }
        Ok(result)
    }
}

/// Adds an error for each factor with too many levels.
pub(crate) fn check_factors(
    cx: &ValidateCx<'_>,
    names: &[String],
    slot: &str,
    report: &mut ValidationReport,
) {
    for name in names {
        let Some(column) = cx.data.column(name) else {
            continue;
        };
        if let Some(error) = too_many(name, column.categorical().levels.len()) {
            report.push(
                Issue::error(error.code, error.message_id, error.message_en)
                    .with_slot(slot)
                    .with_column(name),
            );
        }
    }
}

/// The variable, and the group if there are several.
pub(crate) fn chart_name(variable: &Words, unit: &Unit) -> Words {
    if unit.name == *variable {
        return variable.clone();
    }
    Words::new(
        format!("{}, {}", variable.id, unit.name.id),
        format!("{}, {}", variable.en, unit.name.en),
    )
}

fn too_many(name: &str, levels: usize) -> Option<EngineError> {
    (levels > LEVELS).then(|| {
        EngineError::new(
            ErrorCode::InvalidRequest,
            format!(
                "Faktor \"{name}\" memiliki {levels} nilai berbeda; paling banyak {LEVELS}. Kelompokkan \
                 nilainya lebih dahulu."
            ),
            format!(
                "Factor \"{name}\" has {levels} different values; at most {LEVELS} are possible. Group \
                 its values first."
            ),
        )
    })
}

/// The columns that name a unit.
pub(crate) fn lead_columns(data: &DatasetView<'_>, factors: bool) -> Vec<Column> {
    let mut lead = split_columns(data);
    lead.push(Column::text("variable", w("Variabel", "Variable")));
    if factors {
        lead.push(Column::text("group", w("Kelompok", "Group")));
    }
    lead
}

/// The units of each variable in one split group: all cases, if `total`, and the levels of the
/// factors.
pub(crate) fn group_units(
    cx: &RunCx<'_>,
    group: &Group<'_>,
    names: &[String],
    factors: &[String],
    total: bool,
    listwise: bool,
) -> Result<Vec<Vec<Unit>>, EngineError> {
    let complete = if listwise {
        Some(group.complete(names)?)
    } else {
        None
    };
    let sections = sections(cx, group, factors, total)?;
    let of_variable = |name: &String| -> Result<Vec<Unit>, EngineError> {
        let label = variable(&cx.data, name);
        let of_section = |section: &Section| -> Result<Unit, EngineError> {
            cx.check_cancelled()?;
            let mut lead = split_cells(&group.split);
            lead.push(Cell::Words(label.clone()));
            let mut parts: Vec<Words> = split_name(&group.split).into_iter().collect();
            if !factors.is_empty() {
                lead.push(Cell::Words(section.name.clone()));
                parts.push(section.name.clone());
            }
            let inside = |row: usize| section.rows.as_ref().is_none_or(|rows| rows[row]);
            let usable = |row: usize| complete.as_ref().is_none_or(|rows| rows[row]);
            let values = group.values(name, inside, usable)?;
            let name = split_name(&parts).unwrap_or_else(|| label.clone());
            Ok(Unit::new(lead, name, values))
        };
        sections.iter().map(of_section).collect()
    };
    names.iter().map(of_variable).collect()
}

/// All cases, if wanted, and then the levels of each factor on its own.
fn sections(
    cx: &RunCx<'_>,
    group: &Group<'_>,
    factors: &[String],
    total: bool,
) -> Result<Vec<Section>, EngineError> {
    let mut sections = Vec::new();
    if total {
        sections.push(Section {
            name: w("Semua kasus", "All cases"),
            rows: None,
        });
    }
    for factor in factors {
        let column = group.data.column(factor).ok_or_else(|| unknown(factor))?;
        let label = variable(&cx.data, factor);
        let categories = column.categorical();
        if let Some(error) = too_many(factor, categories.levels.len()) {
            return Err(error);
        }
        for (index, level) in categories.levels.iter().enumerate() {
            let value = level_name(level);
            sections.push(Section {
                name: Words::new(
                    format!("{} = {}", label.id, value.id),
                    format!("{} = {}", label.en, value.en),
                ),
                rows: Some(
                    categories
                        .codes
                        .iter()
                        .map(|&code| code == Some(index))
                        .collect(),
                ),
            });
        }
    }
    Ok(sections)
}

fn robust_table(
    units: &[Unit],
    lead: &[Column],
    trim: f64,
    level: f64,
    request: &MethodRequest,
) -> Table {
    let trimmed: Vec<_> = units.iter().map(|u| u.sample.trimmed(trim)).collect();
    let decimals = decimals_for(trimmed.iter().map(|t| t.se)).max(scale_decimals(units));
    let num = |key: &str, label| Column::num(key, label, decimals);
    let rule = rule(request);
    let [lower, upper] = limit_columns(level, decimals);
    let title = w(
        "Lokasi dan sebaran tahan pencilan",
        "Robust location and spread",
    );
    let mut builder = table("robust", title, lead)
        .column(num("median", w("Median", "Median")))
        .column(num("iqr", w("Rentang antarkuartil", "Interquartile range")))
        .column(num(
            "trimmed_mean",
            Words::new(
                format!("Rata-rata terpangkas {trim}%"),
                format!("{trim}% trimmed mean"),
            ),
        ))
        .column(num("trimmed_se", w("Galat baku", "Std. error")))
        .column(lower)
        .column(upper);
    builder.note(w(
        "Galat baku dan interval kepercayaan berlaku untuk rata-rata terpangkas (Tukey dan McLaughlin).",
        "The standard error and confidence interval belong to the trimmed mean (Tukey and McLaughlin).",
    ));
    builder.note(rule_note(rule));
    for (unit, trimmed) in units.iter().zip(&trimmed) {
        let (low, high) = t_limits(trimmed.mean, trimmed.se, trimmed.df, level);
        let empty = no_values();
        let few = if unit.sample.values().is_empty() {
            no_values()
        } else {
            w(
                "tersisa paling banyak satu kasus setelah pemangkasan",
                "at most one case is left after trimming",
            )
        };
        let quartile = |percent| unit.sample.percentile(percent, rule);
        let mut row = unit.lead.clone();
        row.extend([
            Cell::or(unit.sample.median(), &empty),
            Cell::or(quartile(75.0) - quartile(25.0), &empty),
            Cell::or(trimmed.mean, &empty),
            Cell::or(trimmed.se, &few),
            Cell::or(low, &few),
            Cell::or(high, &few),
        ]);
        builder.row(row);
    }
    builder.build()
}

fn box_table(units: &[Unit], lead: &[Column]) -> Table {
    let decimals = scale_decimals(units);
    let num = |key, id, en| Column::num(key, w(id, en), decimals);
    let title = w("Engsel Tukey dan pencilan", "Tukey's hinges and outliers");
    let mut builder = table("box", title, lead)
        .column(num("hinge_lower", "Engsel bawah", "Lower hinge"))
        .column(num("median", "Median", "Median"))
        .column(num("hinge_upper", "Engsel atas", "Upper hinge"))
        .column(num(
            "whisker_lower",
            "Terkecil tanpa pencilan",
            "Smallest without outliers",
        ))
        .column(num(
            "whisker_upper",
            "Terbesar tanpa pencilan",
            "Largest without outliers",
        ))
        .column(Column::int("outliers", w("Pencilan", "Outliers")))
        .column(Column::int("far", w("Pencilan jauh", "Far outliers")));
    builder.note(w(
        "Pencilan berjarak lebih dari 1,5 kali rentang engsel dari engsel terdekat, pencilan jauh lebih \
         dari 3 kali.",
        "Outliers are more than 1.5 hinge spreads away from the nearer hinge, far outliers more than 3.",
    ));
    for unit in units {
        let parts = Boxed::new(unit);
        let empty = no_values();
        let numbers = [
            parts.lower,
            unit.sample.median(),
            parts.upper,
            parts.whiskers.0,
            parts.whiskers.1,
        ];
        let mut row = unit.lead.clone();
        row.extend(numbers.map(|x| Cell::or(x, &empty)));
        row.extend([parts.outside, parts.far].map(Cell::Number));
        builder.row(row);
    }
    builder.build()
}

/// The highest and lowest cases of each unit. Equal values are listed in the order of the cases.
fn extreme_table(units: &[Unit], lead: &[Column], count: usize) -> Table {
    let mut builder = table("extremes", w("Nilai ekstrem", "Extreme values"), lead)
        .column(Column::text("end", w("Ujung", "End")))
        .column(Column::int("rank", w("Peringkat", "Rank")))
        .column(Column::int("case", w("Kasus", "Case")))
        .column(Column::num(
            "value",
            w("Nilai", "Value"),
            scale_decimals(units),
        ));
    builder.note(w(
        "Kasus adalah nomor baris dalam data.",
        "The case is the row number in the data.",
    ));
    for unit in units {
        let values = &unit.values;
        let mut order: Vec<usize> = (0..values.values.len()).collect();
        let highest = (w("Tertinggi", "Highest"), true);
        let lowest = (w("Terendah", "Lowest"), false);
        for (end, descending) in [highest, lowest] {
            order.sort_unstable_by(|&a, &b| {
                let ascending = values.values[a].total_cmp(&values.values[b]);
                let by_value = if descending {
                    ascending.reverse()
                } else {
                    ascending
                };
                by_value.then(values.cases[a].cmp(&values.cases[b]))
            });
            for (rank, &index) in order.iter().take(count).enumerate() {
                let mut row = unit.lead.clone();
                row.extend([
                    Cell::Words(end.clone()),
                    (rank + 1).into(),
                    values.cases[index].into(),
                    values.values[index].into(),
                ]);
                builder.row(row);
            }
        }
    }
    builder.build()
}
