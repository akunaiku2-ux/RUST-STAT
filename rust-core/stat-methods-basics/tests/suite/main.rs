//! Tests of the methods on certified and published values, on exact identities and on data that
//! leave a statistic undefined.

mod anova;
mod association;
mod assumptions;
mod causal_did;
mod causal_experiment;
mod causal_matching;
mod causal_rdd;
mod causal_sdid;
mod cluster;
mod cochran_q;
mod cohens_kappa;
mod corr;
mod dimred;
mod discriminant;
mod econ_micro;
mod econ_panel;
mod econ_post;
mod econ_ts;
mod effect_size;
mod explore;
mod frequencies;
mod glm;
mod irt;
mod kernel_density;
mod lca;
mod mantel_haenszel;
mod mcnemar;
mod missing;
mod mixed;
mod nonpar;
mod outlier_screening;
mod perf;
mod posthoc;
mod power;
mod profiles;
mod properties;
mod proportion;
mod reg;
mod reliability;
mod risk;
mod robust_location;
mod sample;
mod script_run;
mod sem_cb;
mod sem_eval;
mod sem_pls;
mod summary;
mod survival;
mod ttest;
mod weighted_statistics;

use serde_json::Value;
use stat_contract::{Block, Chart, EngineError, MethodRequest, MethodResult, Table};
use stat_data::method::{Method, MethodRegistry, RunCx, ValidateCx};
use stat_data::testing::DatasetBuilder;
use stat_data::{Dataset, DatasetView};
use std::sync::Arc;

fn method(id: &str) -> Arc<dyn Method> {
    let mut registry = MethodRegistry::new();
    stat_methods_basics::register(&mut registry);
    assert!(registry.problems().is_empty());
    registry.get(id).expect("a registered method")
}

/// Fills in the defaults of the profile, as the engine does.
fn complete(request: &MethodRequest) -> MethodRequest {
    let mut request = request.clone();
    for option in method(&request.method_id).descriptor().options {
        let default = option.default_for(request.profile).clone();
        request.options.entry(option.key).or_insert(default);
    }
    request
}

fn try_run(data: &Dataset, request: &MethodRequest) -> Result<MethodResult, EngineError> {
    let request = complete(request);
    let mut cx = RunCx::new(DatasetView::new(data), &request);
    method(&request.method_id).run(&mut cx, &request)
}

fn run(data: &Dataset, request: &MethodRequest) -> MethodResult {
    try_run(data, request).expect("a result")
}

/// The codes of the issues that the method reports before it runs.
fn issues(data: &Dataset, request: &MethodRequest) -> Vec<String> {
    let request = complete(request);
    let cx = ValidateCx::new(DatasetView::new(data));
    let report = method(&request.method_id).validate(&cx, &request);
    report.issues.into_iter().map(|issue| issue.code).collect()
}

fn dataset(builder: DatasetBuilder) -> Dataset {
    builder.build().expect("consistent")
}

fn table<'a>(result: &'a MethodResult, id: &str) -> &'a Table {
    let tables = result.blocks.iter().filter_map(|block| match block {
        Block::Table(table) => Some(table),
        _ => None,
    });
    let mut found = tables.filter(|table| table.id == id);
    found.next().unwrap_or_else(|| panic!("no table `{id}`"))
}

fn charts(result: &MethodResult) -> Vec<&Chart> {
    let charts = result.blocks.iter().filter_map(|block| match block {
        Block::Chart(chart) => Some(chart),
        _ => None,
    });
    charts.collect()
}

fn column<'a>(table: &'a Table, key: &str) -> Vec<&'a Value> {
    let index = table.columns.iter().position(|column| column.key == key);
    let index = index.unwrap_or_else(|| panic!("no column `{key}`"));
    table.rows.iter().map(|row| &row[index]).collect()
}

/// A column of numbers; empty cells become `NaN`.
fn numbers(table: &Table, key: &str) -> Vec<f64> {
    let cells = column(table, key).into_iter();
    cells.map(|x| x.as_f64().unwrap_or(f64::NAN)).collect()
}

fn texts<'a>(table: &'a Table, key: &str) -> Vec<&'a str> {
    let cells = column(table, key).into_iter();
    cells.map(|x| x.as_str().unwrap_or("")).collect()
}

/// Compares with a printed number: at most half a unit of the last printed digit away.
#[track_caller]
fn assert_printed(actual: f64, printed: &str) {
    let decimals = printed
        .split_once('.')
        .map_or(0, |(_, digits)| digits.len());
    let expected: f64 = printed.parse().expect("a number");
    let unit = libm::pow(10.0, -(decimals as f64));
    // The small allowance covers a value that lies exactly on the boundary.
    assert!(
        (actual - expected).abs() <= 0.5 * unit * (1.0 + 1e-9),
        "{actual} is printed as {printed}"
    );
}

#[track_caller]
fn assert_close(actual: f64, expected: f64, relative: f64) {
    assert!(
        (actual - expected).abs() <= relative * expected.abs(),
        "{actual} instead of {expected}"
    );
}

/// Repeats each value as often as its count says.
fn repeated(counts: &[(f64, usize)]) -> Vec<f64> {
    let values = counts.iter();
    values.flat_map(|&(x, n)| vec![x; n]).collect()
}

/// Pindling (2007), SPSS Supplement Guide. The guide prints statistics only; these are the only ten
/// integers with its percentiles, mean and variance.
const PINDLING: [f64; 10] = [82.0, 83.0, 84.0, 85.0, 85.0, 86.0, 86.0, 87.0, 89.0, 90.0];

/// SAS UNIVARIATE example 4.1: systolic blood pressure of 22 patients.
const SYSTOLIC: [f64; 22] = [
    120.0, 96.0, 100.0, 120.0, 140.0, 120.0, 165.0, 110.0, 119.0, 125.0, 133.0, 108.0, 110.0,
    130.0, 120.0, 134.0, 118.0, 122.0, 122.0, 122.0, 112.0, 122.0,
];

/// `mpg` of the Stata data set `auto`, 74 cars.
fn mpg() -> Vec<f64> {
    let counts = [
        (12, 2),
        (14, 6),
        (15, 2),
        (16, 4),
        (17, 4),
        (18, 9),
        (19, 8),
        (20, 3),
        (21, 5),
        (22, 5),
        (23, 3),
        (24, 4),
        (25, 5),
        (26, 3),
        (28, 3),
        (29, 1),
        (30, 2),
        (31, 1),
        (34, 1),
        (35, 2),
        (41, 1),
    ];
    repeated(&counts.map(|(x, n)| (f64::from(x), n)))
}

/// A contingency table as data: the variables `row` and `column` with codes from 1 and the counts
/// as the weight `n`. Empty cells are left out.
fn crosstab(cells: &[&[f64]]) -> DatasetBuilder {
    let (mut rows, mut columns, mut counts) = (Vec::new(), Vec::new(), Vec::new());
    for (i, line) in cells.iter().enumerate() {
        for (j, &count) in line.iter().enumerate().filter(|cell| *cell.1 > 0.0) {
            rows.push((i + 1) as f64);
            columns.push((j + 1) as f64);
            counts.push(count);
        }
    }
    DatasetBuilder::new()
        .numeric("row", &rows)
        .numeric("column", &columns)
        .numeric("n", &counts)
        .weight("n")
}
