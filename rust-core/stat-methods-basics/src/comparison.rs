//! What methods that compare groups share: variables, groups, their statistics and box plots.

use stat_contract::{
    Chart, EngineError, MethodDescriptor, MethodRequest, MethodResult, OptionSpec, Profile, Table,
    ValidationReport,
};
use stat_data::method::{RunCx, ValidateCx};
use stat_report::{Cell, Column, TableBuilder, Words, decimals_for};

use crate::crosstabs::{check_categories, check_different, slot};
use crate::descriptives::explore::{group_units, lead_columns};
use crate::descriptives::{Unit, chart, scale_decimals, table};
use crate::frame::{
    check_numeric, groups, listwise, missing_option, numeric_slot, result_of, split_cells,
    split_name, variable, w,
};

const SLOT: &str = "variables";
const GROUP: &str = "group";

/// The most comparisons with box plots.
const CHARTS: usize = 12;

pub(crate) fn slots(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_slot(numeric_slot(SLOT, "Variabel", "Variables"))
        .with_slot(slot(GROUP, "Kelompok", "Group"))
}

/// The options of the tests of assumptions, which SPSS runs as part of its procedure for exploring
/// data.
pub(crate) fn explore_options(descriptor: MethodDescriptor) -> MethodDescriptor {
    descriptor
        .with_option(missing_option("pairwise").with_default_for(Profile::Spss, "listwise"))
        .with_option(charts_option())
}

pub(crate) fn charts_option() -> OptionSpec {
    OptionSpec::boolean("charts", "Grafik", "Charts", true)
}

/// Checks the variables, and that the group has between two and `most` categories.
pub(crate) fn validate(
    cx: &ValidateCx<'_>,
    request: &MethodRequest,
    most: usize,
) -> ValidationReport {
    let (names, group) = (request.role(SLOT), request.role(GROUP));
    let mut report = check_numeric(cx, names, SLOT);
    for name in group {
        check_categories(&cx.data, GROUP, name, most, &mut report);
    }
    for name in names {
        check_different(GROUP, std::slice::from_ref(name), group, &mut report);
    }
    report
}

/// The groups of one variable that have cases.
pub(crate) struct Set {
    /// Split values and variable.
    pub lead: Vec<Cell>,
    /// Variable and split values, for charts.
    pub title: Words,
    pub units: Vec<Unit>,
    n: f64,
    /// Weight of the cases without a value or without a group.
    missing: f64,
}

pub(crate) struct Comparison {
    result: MethodResult,
    pub sets: Vec<Set>,
    /// The tables of the test itself, which each method adds.
    pub tables: Vec<Table>,
    groups: Table,
    cases: Table,
    pub charts: Vec<Chart>,
}

impl Comparison {
    pub fn new(
        cx: &RunCx<'_>,
        request: &MethodRequest,
        descriptor: MethodDescriptor,
    ) -> Result<Self, EngineError> {
        let names = request.role(SLOT);
        let factor = request.role(GROUP);
        let mut result = result_of(descriptor);
        let groups = groups(cx, &mut result);
        let mut sets = Vec::new();
        let mut charts = Vec::new();
        let drawn = request.option_bool("charts") != Some(false);
        let many = drawn && groups.len() * names.len() > CHARTS;
        if many {
            result.warn(
                "W_CHARTS_OMITTED",
                &format!("Diagram kotak hanya dibuat untuk paling banyak {CHARTS} perbandingan."),
                &format!("Box plots are only made for at most {CHARTS} comparisons."),
            );
        }
        for (index, group) in groups.iter().enumerate() {
            cx.progress((80 * index / groups.len()) as u8, "groups");
            let all = group_units(cx, group, names, &[], true, listwise(request))?;
            let parts = group_units(cx, group, names, factor, false, listwise(request))?;
            for (number, ((name, all), mut units)) in names.iter().zip(all).zip(parts).enumerate() {
                units.retain(|unit| !unit.sample.values().is_empty());
                let label = variable(&cx.data, name);
                let title = match split_name(&group.split) {
                    Some(split) => Words::new(
                        format!("{}, {}", label.id, split.id),
                        format!("{}, {}", label.en, split.en),
                    ),
                    None => label.clone(),
                };
                if drawn && !many {
                    let id = format!("box_{}_{}", number + 1, index + 1);
                    charts.extend(chart::boxes(
                        &id,
                        &title,
                        &units.iter().collect::<Vec<&Unit>>(),
                    ));
                }
                let mut lead = split_cells(&group.split);
                lead.push(label.into());
                let total: f64 = all.iter().map(|u| u.sample.n() + u.values.missing).sum();
                let n = units.iter().map(|unit| unit.sample.n()).sum::<f64>();
                // Fractional weights leave a rounding error.
                let missing = total - n;
                sets.push(Set {
                    lead,
                    title,
                    n,
                    missing: if missing > 1e-9 * total { missing } else { 0.0 },
                    units,
                });
            }
        }
        Ok(Self {
            groups: group_table(cx, &sets),
            cases: case_table(cx, &sets),
            result,
            sets,
            tables: Vec::new(),
            charts,
        })
    }

    pub fn table(&self, cx: &RunCx<'_>, id: &str, title: Words) -> TableBuilder {
        table(id, title, &lead_columns(&cx.data, false))
    }

    /// The result: cases, groups, the tables of the method and charts.
    pub fn finish(self) -> MethodResult {
        let mut result = self.result;
        result.push(self.cases);
        result.push(self.groups);
        for table in self.tables {
            result.push(table);
        }
        for chart in self.charts {
            result.push(chart);
        }
        result
    }
}

fn case_table(cx: &RunCx<'_>, sets: &[Set]) -> Table {
    let lead = lead_columns(&cx.data, false);
    let mut builder = table("cases", w("Kasus", "Cases"), &lead)
        .column(Column::int("n", w("N", "N")))
        .column(Column::int("missing", w("Hilang", "Missing")))
        .column(Column::int("groups", w("Kelompok", "Groups")))
        .column(Column::num(
            "variance_ratio",
            w("Varians terbesar / terkecil", "Largest / smallest variance"),
            2,
        ));
    builder.note(w(
        "Kasus tanpa nilai atau tanpa kelompok dihitung sebagai hilang.",
        "Cases without a value or without a group count as missing.",
    ));
    for set in sets {
        let variances = || set.units.iter().map(|unit| unit.moments.variance);
        let largest = variances().fold(0.0_f64, f64::max);
        let smallest = variances().fold(f64::INFINITY, f64::min);
        let complete = set.units.len() > 1 && variances().all(f64::is_finite) && smallest > 0.0;
        let ratio = if complete {
            largest / smallest
        } else {
            f64::NAN
        };
        let mut row = set.lead.clone();
        row.extend([
            Cell::Number(set.n),
            Cell::Number(set.missing),
            set.units.len().into(),
            Cell::or(
                ratio,
                &w(
                    "sebuah kelompok tidak memiliki varians atau variansnya nol",
                    "a group has no variance or a variance of zero",
                ),
            ),
        ]);
        builder.row(row);
    }
    builder.build()
}

fn group_table(cx: &RunCx<'_>, sets: &[Set]) -> Table {
    let units = || sets.iter().flat_map(|set| &set.units);
    let decimals = sets
        .iter()
        .map(|set| scale_decimals(&set.units))
        .max()
        .unwrap_or(2);
    let num = |key, id, en| Column::num(key, w(id, en), decimals);
    let lead = lead_columns(&cx.data, true);
    let mut builder = table("groups", w("Kelompok", "Groups"), &lead)
        .column(Column::int("n", w("N", "N")))
        .column(num("mean", "Rata-rata", "Mean"))
        .column(num("median", "Median", "Median"))
        .column(num("sd", "Simpangan baku", "Std. deviation"))
        .column(Column::num(
            "variance",
            w("Varians", "Variance"),
            decimals_for(units().map(|unit| unit.moments.variance)),
        ))
        .column(Column::num(
            "se",
            w("Galat baku rata-rata", "Std. error of the mean"),
            decimals_for(units().map(|unit| unit.moments.se())),
        ));
    for unit in units() {
        let two = unit.reason("two", "dua");
        let mut row = unit.lead.clone();
        row.extend([
            Cell::Number(unit.moments.n),
            Cell::Number(unit.moments.mean),
            Cell::Number(unit.sample.median()),
            Cell::or(unit.moments.sd, &two),
            Cell::or(unit.moments.variance, &two),
            Cell::or(unit.moments.se(), &two),
        ]);
        builder.row(row);
    }
    builder.build()
}
