//! `general.descriptives.frequencies`: frequency tables with percentages and modes.

use std::cmp::Ordering;

use stat_contract::{
    ChartKind, EngineError, ErrorCode, Issue, MethodDescriptor, MethodRequest, MethodResult,
    OptionSpec, Reference, Scalar, Slot, ValidationReport, VerificationLevel,
};
use stat_data::method::{Method, RunCx, ValidateCx};
use stat_report::{Cell, ChartBuilder, Column, Positions, TableBuilder, Trace, Words};

use super::{PROFILES, no_values, table};
use crate::frame::{
    Group, groups, level_name, result_of, scalar, split_cells, split_columns, split_name, unknown,
    variable, w,
};

const SLOT: &str = "variables";

/// The most categories in a bar chart.
const BARS: usize = 50;

/// The most modes that are listed.
const MODES: usize = 10;

pub(crate) struct Frequencies;

/// A value and the weight of its cases.
struct Row {
    value: Words,
    label: Option<Words>,
    /// What to call it in a chart.
    name: Words,
    count: f64,
}

/// The distribution of one variable in one group.
struct Counts {
    rows: Vec<Row>,
    /// Codes that the user has declared missing, and the system-missing cases last.
    missing: Vec<Row>,
}

fn weight_of(rows: &[Row]) -> f64 {
    let counts: Vec<f64> = rows.iter().map(|row| row.count).collect();
    stat_math::summation::sum(&counts)
}

fn compare(a: &Scalar, b: &Scalar) -> Ordering {
    match (a, b) {
        (Scalar::Number(a), Scalar::Number(b)) => a.total_cmp(b),
        (Scalar::Text(a), Scalar::Text(b)) => a.cmp(b),
        (Scalar::Number(_), Scalar::Text(_)) => Ordering::Less,
        (Scalar::Text(_), Scalar::Number(_)) => Ordering::Greater,
    }
}

impl Counts {
    fn new(group: &Group<'_>, name: &str) -> Result<Self, EngineError> {
        let column = group.data.column(name).ok_or_else(|| unknown(name))?;
        let categories = column.categorical();
        let mut weights: Vec<Vec<f64>> = vec![Vec::new(); categories.levels.len()];
        let mut system = Vec::new();
        let mut declared: Vec<(Scalar, f64)> = Vec::new();
        for (row, code) in categories.codes.iter().enumerate() {
            let weight = group.weight(row);
            if weight == 0.0 {
                continue;
            }
            match code {
                Some(code) => weights[*code].push(weight),
                None => match column.value(row) {
                    Some(value) => declared.push((value, weight)),
                    None => system.push(weight),
                },
            }
        }
        let sum = |weights: &[f64]| stat_math::summation::sum(weights);
        let rows = categories
            .levels
            .iter()
            .zip(&weights)
            // A category whose cases all have weight zero does not occur.
            .filter(|(_, weights)| !weights.is_empty())
            .map(|(level, weights)| Row {
                value: Words::same(&scalar(&level.value)),
                label: level.label.as_deref().map(Words::same),
                name: level_name(level),
                count: sum(weights),
            })
            .collect();
        declared.sort_by(|a, b| compare(&a.0, &b.0));
        let mut missing: Vec<Row> = declared
            .chunk_by(|a, b| a.0 == b.0)
            .map(|same| {
                let value = &same[0].0;
                let labels = column.value_labels();
                let label = labels.iter().find(|(code, _)| code == value);
                let weights: Vec<f64> = same.iter().map(|(_, weight)| *weight).collect();
                Row {
                    value: Words::same(&scalar(value)),
                    label: label.map(|(_, text)| Words::same(text)),
                    name: Words::same(&scalar(value)),
                    count: sum(&weights),
                }
            })
            .collect();
        if !system.is_empty() {
            let name = w("Hilang (sistem)", "System missing");
            missing.push(Row {
                value: name.clone(),
                label: None,
                name,
                count: sum(&system),
            });
        }
        Ok(Self { rows, missing })
    }

    /// The most frequent values in ascending order. None when every value occurs once.
    fn modes(&self) -> (Vec<&Row>, f64) {
        let highest = self.rows.iter().map(|row| row.count).fold(0.0, f64::max);
        if highest <= 1.0 && self.rows.len() > 1 {
            return (Vec::new(), highest);
        }
        let modes = self.rows.iter().filter(|row| row.count == highest);
        (modes.collect(), highest)
    }

    fn sort(&mut self, order: Option<&str>) {
        match order {
            Some("value_descending") => self.rows.reverse(),
            // Both sorts keep the order of the values where the counts are equal.
            Some("count_descending") => self.rows.sort_by(|a, b| b.count.total_cmp(&a.count)),
            Some("count_ascending") => self.rows.sort_by(|a, b| a.count.total_cmp(&b.count)),
            _ => {}
        }
    }
}

impl Method for Frequencies {
    fn descriptor(&self) -> MethodDescriptor {
        MethodDescriptor::new(
            "general.descriptives.frequencies",
            "Tabel frekuensi",
            "Frequencies",
        )
        .with_description(
            "Menghitung frekuensi, persentase, dan persentase kumulatif setiap nilai, termasuk nilai \
             hilang, serta modus.",
            "Counts how often each value occurs, with percentages, cumulative percentages, missing \
             values and modes.",
        )
        .with_profiles(&PROFILES)
        .with_slot(Slot::new(SLOT, "Variabel", "Variables").with_count(1, None))
        .with_option(OptionSpec::choice(
            "order",
            "Urutan nilai",
            "Order of the values",
            &[
                "value_ascending",
                "value_descending",
                "count_descending",
                "count_ascending",
            ],
            "value_ascending",
        ))
        .with_option(
            OptionSpec::integer(
                "max_categories",
                "Jumlah baris terbanyak",
                "Largest number of rows",
                200,
            )
            .with_range(Some(1.0), Some(10_000.0))
            .advanced(),
        )
        .with_option(OptionSpec::boolean(
            "charts",
            "Diagram batang",
            "Bar chart",
            true,
        ))
        .with_reference(
            Reference::new(
                "sas_univariate",
                "SAS Institute Inc. Base SAS 9.4 Procedures Guide: Statistical Procedures, The \
                 UNIVARIATE Procedure.",
                "Contoh terbitan dengan beberapa modus.",
                "A published example with several modes.",
            )
            .with_url(
                "http://support.sas.com/documentation/cdl/en/procstat/67528/HTML/default/procstat_univariate_examples02.htm",
            )
            .verified(),
        )
        .with_verification(
            VerificationLevel::Published,
            &[
                "SPSS Frequencies output for 30 test scores (scribd.com/doc/139516624)",
                "SAS UNIVARIATE example 4.2, modes of 30 exam scores",
            ],
        )
    }

    fn validate(&self, cx: &ValidateCx<'_>, request: &MethodRequest) -> ValidationReport {
        let mut report = ValidationReport::new();
        for name in request.role(SLOT) {
            let Some(column) = cx.data.column(name) else {
                continue;
            };
            if column.n_missing() == column.len() {
                let issue = Issue::warning(
                    "W_NO_VALUES",
                    format!("Variabel \"{name}\" tidak memiliki nilai."),
                    format!("Variable \"{name}\" has no values."),
                );
                report.push(issue.with_slot(SLOT).with_column(name));
            }
        }
        report
    }

    fn run(
        &self,
        cx: &mut RunCx<'_>,
        request: &MethodRequest,
    ) -> Result<MethodResult, EngineError> {
        let names = request.role(SLOT);
        let limit = request.option_i64("max_categories").unwrap_or(200);
        let limit = usize::try_from(limit).ok().filter(|&limit| limit > 0);
        let limit = limit.ok_or_else(|| {
            EngineError::new(
                ErrorCode::InvalidRequest,
                "Jumlah baris harus positif.",
                "The number of rows must be positive.",
            )
        })?;
        let order = request.option_str("order");
        let mut result = result_of(self.descriptor());
        let groups = groups(cx, &mut result);
        let split = split_columns(&cx.data);
        let mut lead = split.clone();
        lead.push(Column::text("variable", w("Variabel", "Variable")));
        let mut overview = table("statistics", w("Statistik", "Statistics"), &lead)
            .column(Column::int("n", w("N valid", "Valid N")))
            .column(Column::int("missing", w("Hilang", "Missing")))
            .column(Column::int(
                "distinct",
                w("Nilai berbeda", "Different values"),
            ))
            .column(Column::text("mode", w("Modus", "Mode")))
            .column(Column::int(
                "mode_count",
                w("Frekuensi modus", "Count of the mode"),
            ));
        let mut blocks: Vec<stat_contract::Block> = Vec::new();
        for (number, name) in names.iter().enumerate() {
            cx.progress((100 * number / names.len()) as u8, "variables");
            let label = variable(&cx.data, name);
            let id = number + 1;
            let mut frequencies = frequency_table(&format!("frequencies_{id}"), &label, &split);
            let mut chart = bar_chart(&format!("bars_{id}"), &label);
            let mut drawn = false;
            let mut hidden = 0;
            for group in &groups {
                cx.check_cancelled()?;
                let mut counts = Counts::new(group, name)?;
                let mut row = split_cells(&group.split);
                row.push(Cell::Words(label.clone()));
                row.extend(overview_cells(&counts));
                overview.row(row);
                counts.sort(order);
                if (1..=BARS).contains(&counts.rows.len()) {
                    let values: Vec<Words> = counts.rows.iter().map(|r| r.name.clone()).collect();
                    let heights: Vec<f64> = counts.rows.iter().map(|r| r.count).collect();
                    let series = split_name(&group.split);
                    let series = series.unwrap_or_else(|| w("Frekuensi", "Frequency"));
                    chart.series(Trace::bars(series, Positions::Names(&values), &heights));
                    drawn = true;
                }
                hidden += counts.rows.len().saturating_sub(limit);
                add_rows(&mut frequencies, &split_cells(&group.split), &counts, limit);
            }
            if hidden > 0 {
                result.warn(
                    "W_CATEGORIES_COLLAPSED",
                    &format!(
                        "Variabel \"{name}\" memiliki terlalu banyak nilai; {hidden} nilai digabung dalam \
                         satu baris."
                    ),
                    &format!(
                        "Variable \"{name}\" has too many values; {hidden} values are combined in one row."
                    ),
                );
            }
            blocks.push(frequencies.build().into());
            if drawn && request.option_bool("charts") != Some(false) {
                blocks.push(chart.build().into());
            }
        }
        result.push(overview.build());
        for block in blocks {
            result.push(block);
        }
        Ok(result)
    }
}

fn overview_cells(counts: &Counts) -> Vec<Cell> {
    let (modes, highest) = counts.modes();
    let reason = if counts.rows.is_empty() {
        no_values()
    } else {
        w(
            "tidak ada nilai yang muncul lebih dari sekali",
            "no value occurs more than once",
        )
    };
    let (mode, count) = if modes.is_empty() {
        (Cell::Undefined(reason.clone()), Cell::Undefined(reason))
    } else {
        let list = |language: fn(&Words) -> &str, more: &str| {
            let names = modes.iter().take(MODES).map(|row| language(&row.name));
            let mut text = names.collect::<Vec<_>>().join(", ");
            if modes.len() > MODES {
                text.push_str(&format!(" (+{} {more})", modes.len() - MODES));
            }
            text
        };
        let text = Words::new(list(|w| &w.id, "lainnya"), list(|w| &w.en, "more"));
        (Cell::Words(text), Cell::Number(highest))
    };
    vec![
        Cell::Number(weight_of(&counts.rows)),
        Cell::Number(weight_of(&counts.missing)),
        counts.rows.len().into(),
        mode,
        count,
    ]
}

fn bar_chart(id: &str, label: &Words) -> ChartBuilder {
    ChartBuilder::new(
        id,
        ChartKind::Generic,
        label.clone(),
        label.clone(),
        w("Frekuensi", "Frequency"),
    )
}

fn frequency_table(id: &str, label: &Words, split: &[Column]) -> TableBuilder {
    table(id, label.clone(), split)
        .column(Column::text("status", w("Status", "Status")))
        .column(Column::text("value", w("Nilai", "Value")))
        .column(Column::text("label", w("Label", "Label")))
        .column(Column::int("count", w("Frekuensi", "Frequency")))
        .column(Column::num("percent", w("Persen", "Percent"), 1))
        .column(Column::num(
            "valid_percent",
            w("Persen valid", "Valid percent"),
            1,
        ))
        .column(Column::num(
            "cumulative_percent",
            w("Persen kumulatif", "Cumulative percent"),
            1,
        ))
}

/// Valid values, their total, missing values and the total of all cases, as in SPSS.
fn add_rows(table: &mut TableBuilder, lead: &[Cell], counts: &Counts, limit: usize) {
    let valid = weight_of(&counts.rows);
    let absent = weight_of(&counts.missing);
    let all = valid + absent;
    let mut add =
        |status: &Words, value: Cell, label: Option<&Words>, count: f64, more: [Cell; 2]| {
            let mut row = lead.to_vec();
            let label = label.map_or(Cell::Blank, |label| Cell::Words(label.clone()));
            row.extend([Cell::Words(status.clone()), value, label, count.into()]);
            row.push(Cell::or(
                100.0 * count / all,
                &w("tidak ada kasus", "there are no cases"),
            ));
            row.extend(more);
            table.row(row);
        };
    let status = w("Valid", "Valid");
    let mut before = 0.0_f64;
    let mut cumulative = |count: f64| {
        before += count;
        100.0 * before / valid
    };
    let shown = counts.rows.len().min(limit);
    for row in &counts.rows[..shown] {
        let percents = [100.0 * row.count / valid, cumulative(row.count)];
        add(
            &status,
            Cell::Words(row.value.clone()),
            row.label.as_ref(),
            row.count,
            percents.map(Cell::Number),
        );
    }
    let rest = &counts.rows[shown..];
    if !rest.is_empty() {
        let count = weight_of(rest);
        let name = Words::new(
            format!("({} nilai lain)", rest.len()),
            format!("({} other values)", rest.len()),
        );
        let percents = [100.0 * count / valid, 100.0];
        add(
            &status,
            Cell::Words(name),
            None,
            count,
            percents.map(Cell::Number),
        );
    }
    let total = w("Jumlah", "Total");
    if !counts.missing.is_empty() {
        if valid > 0.0 {
            let percents = [Cell::Number(100.0), Cell::Blank];
            add(&status, Cell::Words(total.clone()), None, valid, percents);
        }
        let status = w("Hilang", "Missing");
        for row in &counts.missing {
            let blank = [Cell::Blank, Cell::Blank];
            let value = Cell::Words(row.value.clone());
            add(&status, value, row.label.as_ref(), row.count, blank);
        }
    }
    let share = if absent > 0.0 || valid == 0.0 {
        Cell::Blank
    } else {
        Cell::Number(100.0)
    };
    add(&total, Cell::Blank, None, all, [share, Cell::Blank]);
}
