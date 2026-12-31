//! Tests for `script.run.*` (C-034) on a synthetic anchor (n=12).
//! The regression coefficients and pooled t-tests were recomputed with
//! statsmodels 0.15.0 and SciPy (`ttest_ind`, equal variances); summaries
//! and correlations with numpy. Specification:
//! `docs/literature/script-run.md`.

use stat_contract::{MethodRequest, MethodResult};

use crate::{dataset, numbers, run, table, texts, try_run};

const STATA: &str = "script.run.stata";
const SPSS: &str = "script.run.spss";
const EVIEWS: &str = "script.run.eviews";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

fn anchor_data() -> stat_data::Dataset {
    dataset(
        stat_data::testing::DatasetBuilder::new()
            .numeric("x", &AX)
            .numeric("g", &AG)
            .numeric("y", &AY)
            .numeric("z", &AZ)
            .numeric("t", &AT),
    )
}

fn script_request(id: &str, script: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_option("script", script)
}

#[test]
fn stata_subset_printed() {
    let script = r##"set more off
use "anchor.dta", clear
generate w = 2*x + z
replace w = w + 1 if g == 1
summarize y x w
regress y x z
ttest y, by(g)
corr y x
drop z
sort x
keep y x w g t
"##;
    let res = run(&anchor_data(), &script_request(STATA, script));
    let vars = texts(table(&res, "summary"), "variable");
    assert_eq!(vars, ["y", "x", "w"]);
    for (row, expected) in [14.125, 4.425, 11.53333333].iter().enumerate() {
        assert!(close(cell(&res, "summary", "mean", row), *expected, 1e-6));
    }
    for (row, expected) in [2.79158639, 1.92075979, 4.65233731].iter().enumerate() {
        assert!(close(cell(&res, "summary", "sd", row), *expected, 1e-6));
    }
    assert!(close(cell(&res, "summary", "min", 2), 4.0, 1e-9));
    assert!(close(cell(&res, "summary", "max", 2), 19.1, 1e-9));
    let terms = texts(table(&res, "regression"), "term");
    assert_eq!(terms, ["_cons", "x", "z"]);
    for (row, expected) in [10.07304209, 0.68124063, 0.47517624].iter().enumerate() {
        assert!(close(
            cell(&res, "regression", "estimate", row),
            *expected,
            1e-6
        ));
    }
    for (row, expected) in [2.00853492, 0.43664672, 0.70844210].iter().enumerate() {
        assert!(close(cell(&res, "regression", "se", row), *expected, 1e-6));
    }
    for (row, expected) in [5.01511923, 1.56016431, 0.67073406].iter().enumerate() {
        assert!(close(cell(&res, "regression", "t", row), *expected, 1e-6));
    }
    for (row, expected) in [0.00072389, 0.15315287, 0.51922995].iter().enumerate() {
        assert!(close(cell(&res, "regression", "p", row), *expected, 1e-6));
    }
    assert!(close(cell(&res, "ttest", "value", 1), 11.78333333, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 3), 16.46666667, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 4), 4.68333333, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 5), 0.81489604, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 6), 5.74715437, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 7), 10.0, 1e-9));
    assert!(close(cell(&res, "ttest", "value", 8), 0.00018589, 1e-6));
    assert!(close(cell(&res, "correlation", "correlation", 1), 0.55682586, 1e-6));
    assert!(close(cell(&res, "correlation", "correlation", 2), 0.55682586, 1e-6));
    let final_vars = texts(table(&res, "dataset"), "variable");
    assert_eq!(final_vars, ["y", "x", "w", "g", "t"]);
    assert!(close(cell(&res, "dataset", "observations", 0), 12.0, 1e-9));
    assert!(close(cell(&res, "dataset", "missing", 2), 0.0, 1e-9));
}

#[test]
fn spss_subset_printed() {
    let script = r##"GET FILE = 'anchor.sav'.
COMPUTE W = 2*X + Z.
IF (G EQ 1) W = W + 1.
SELECT IF (X GT 2).
DESCRIPTIVES VARIABLES=Y W /STATISTICS=MEAN STDDEV MIN MAX.
REGRESSION /DEPENDENT Y /METHOD=ENTER X Z.
T-TEST GROUPS=G(0 1) /VARIABLES=Y.
EXECUTE.
"##;
    let res = run(&anchor_data(), &script_request(SPSS, script));
    let vars = texts(table(&res, "summary"), "variable");
    assert_eq!(vars, ["y", "w"]);
    assert!(close(cell(&res, "summary", "n", 0), 11.0, 1e-9));
    assert!(close(cell(&res, "summary", "mean", 0), 14.51818182, 1e-6));
    assert!(close(cell(&res, "summary", "sd", 0), 2.55570663, 1e-6));
    assert!(close(cell(&res, "summary", "mean", 1), 12.21818182, 1e-6));
    assert!(close(cell(&res, "summary", "sd", 1), 4.19733682, 1e-6));
    let terms = texts(table(&res, "regression"), "term");
    assert_eq!(terms, ["(Constant)", "x", "z"]);
    for (row, expected) in [11.37166059, 0.35374093, 0.66867071].iter().enumerate() {
        assert!(close(
            cell(&res, "regression", "estimate", row),
            *expected,
            1e-6
        ));
    }
    for (row, expected) in [2.39535677, 0.54675985, 0.73489822].iter().enumerate() {
        assert!(close(cell(&res, "regression", "se", row), *expected, 1e-6));
    }
    for (row, expected) in [4.74737655, 0.64697679, 0.90988206].iter().enumerate() {
        assert!(close(cell(&res, "regression", "t", row), *expected, 1e-6));
    }
    for (row, expected) in [0.00145013, 0.53576496, 0.38947489].iter().enumerate() {
        assert!(close(cell(&res, "regression", "p", row), *expected, 1e-6));
    }
    assert!(close(cell(&res, "ttest", "value", 0), 5.0, 1e-9));
    assert!(close(cell(&res, "ttest", "value", 1), 12.18, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 3), 16.46666667, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 4), 4.28666667, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 5), 0.78696479, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 6), 5.44708826, 1e-6));
    assert!(close(cell(&res, "ttest", "value", 7), 9.0, 1e-9));
    assert!(close(cell(&res, "ttest", "value", 8), 0.00040721, 1e-6));
    let final_vars = texts(table(&res, "dataset"), "variable");
    assert_eq!(final_vars, ["x", "g", "y", "z", "t", "w"]);
    assert!(close(cell(&res, "dataset", "observations", 0), 11.0, 1e-9));
}

#[test]
fn eviews_subset_printed() {
    let script = "series w = 2*x + z\nscalar mw = @mean(w)\nscalar mx = @mean(x)\nseries x2 = x^2\nsmpl 3 10\nseries q = x + 1\nequation eq1.ls y c x\n";
    let res = run(&anchor_data(), &script_request(EVIEWS, script));
    let names = texts(table(&res, "scalars"), "scalar");
    assert_eq!(names, ["mw", "mx"]);
    assert!(close(cell(&res, "scalars", "value", 0), 11.03333333, 1e-6));
    assert!(close(cell(&res, "scalars", "value", 1), 4.425, 1e-9));
    let terms = texts(table(&res, "regression"), "term");
    assert_eq!(terms, ["c", "x"]);
    for (row, expected) in [12.76390346, 0.45036726].iter().enumerate() {
        assert!(close(
            cell(&res, "regression", "estimate", row),
            *expected,
            1e-6
        ));
    }
    for (row, expected) in [2.83152549, 0.57551509].iter().enumerate() {
        assert!(close(cell(&res, "regression", "se", row), *expected, 1e-6));
    }
    for (row, expected) in [0.00407008, 0.46364952].iter().enumerate() {
        assert!(close(cell(&res, "regression", "p", row), *expected, 1e-6));
    }
    let final_vars = texts(table(&res, "dataset"), "variable");
    assert_eq!(final_vars, ["x", "g", "y", "z", "t", "w", "x2", "q"]);
    assert!(close(cell(&res, "dataset", "missing", 7), 4.0, 1e-9));
    assert!(close(cell(&res, "dataset", "missing", 5), 0.0, 1e-9));
}

#[test]
fn empty_script_rejected() {
    assert!(try_run(&anchor_data(), &script_request(STATA, "  \n")).is_err());
}

#[test]
fn unknown_command_rejected() {
    assert!(try_run(&anchor_data(), &script_request(STATA, "frobnicate x\n")).is_err());
}

#[test]
fn unknown_variable_rejected() {
    assert!(try_run(&anchor_data(), &script_request(STATA, "regress y nosuchvar\n")).is_err());
}

const AX: [f64; 12] = [
    2.5,
    1.0,
    4.2,
    3.1,
    5.8,
    2.9,
    6.4,
    4.7,
    3.3,
    7.1,
    5.2,
    6.9,
];

const AG: [f64; 12] = [
    0.0,
    0.0,
    0.0,
    1.0,
    1.0,
    1.0,
    0.0,
    1.0,
    0.0,
    1.0,
    1.0,
    0.0,
];

const AY: [f64; 12] = [
    10.2,
    9.8,
    12.5,
    15.1,
    16.4,
    14.9,
    11.7,
    17.2,
    12.9,
    18.3,
    16.9,
    13.6,
];

const AZ: [f64; 12] = [
    0.5,
    2.0,
    1.2,
    3.4,
    2.2,
    0.8,
    4.1,
    2.7,
    1.9,
    3.9,
    2.4,
    1.1,
];

const AT: [f64; 12] = [
    1.0,
    2.0,
    3.0,
    4.0,
    5.0,
    6.0,
    7.0,
    8.0,
    9.0,
    10.0,
    11.0,
    12.0,
];
