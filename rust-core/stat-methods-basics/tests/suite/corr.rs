use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::corr::{kendall_tau_b, partial, pearson, spearman};

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table, texts};

const PEARSON: &str = "general.corr.pearson";
const SPEARMAN: &str = "general.corr.spearman";
const KENDALL: &str = "general.corr.kendall_tau_b";
const PARTIAL: &str = "general.corr.partial";

/// Hollander & Wolfe tuna data, as printed in the R `cor.test` manual (n = 9, no ties).
const TUNA_X: [f64; 9] = [44.4, 45.9, 41.9, 53.3, 44.7, 44.1, 50.7, 45.2, 60.1];
const TUNA_Y: [f64; 9] = [2.6, 3.1, 2.5, 5.0, 3.6, 4.0, 5.2, 2.8, 3.8];

/// Stata's automobile data set `auto` (74 cars), in dataset order.
const PRICE: [f64; 74] = [
    4099.0, 4749.0, 3799.0, 4816.0, 7827.0, 5788.0, 4453.0, 5189.0, 10372.0, 4082.0, 11385.0,
    14500.0, 15906.0, 3299.0, 5705.0, 4504.0, 5104.0, 3667.0, 3955.0, 3984.0, 4010.0, 5886.0,
    6342.0, 4389.0, 4187.0, 11497.0, 13594.0, 13466.0, 3829.0, 5379.0, 6165.0, 4516.0, 6303.0,
    3291.0, 8814.0, 5172.0, 4733.0, 4890.0, 4181.0, 4195.0, 10371.0, 4647.0, 4425.0, 4482.0,
    6486.0, 4060.0, 5798.0, 4934.0, 5222.0, 4723.0, 4424.0, 4172.0, 9690.0, 6295.0, 9735.0, 6229.0,
    4589.0, 5079.0, 8129.0, 4296.0, 5799.0, 4499.0, 3995.0, 12990.0, 3895.0, 3798.0, 5899.0,
    3748.0, 5719.0, 7140.0, 5397.0, 4697.0, 6850.0, 11995.0,
];
const MPG: [f64; 74] = [
    22.0, 17.0, 22.0, 20.0, 15.0, 18.0, 26.0, 20.0, 16.0, 19.0, 14.0, 14.0, 21.0, 29.0, 16.0, 22.0,
    22.0, 24.0, 19.0, 30.0, 18.0, 16.0, 17.0, 28.0, 21.0, 12.0, 12.0, 14.0, 22.0, 14.0, 15.0, 18.0,
    14.0, 20.0, 21.0, 19.0, 19.0, 18.0, 19.0, 24.0, 16.0, 28.0, 34.0, 25.0, 26.0, 18.0, 18.0, 18.0,
    19.0, 19.0, 19.0, 24.0, 17.0, 23.0, 25.0, 23.0, 35.0, 24.0, 21.0, 21.0, 25.0, 28.0, 30.0, 14.0,
    26.0, 35.0, 18.0, 31.0, 18.0, 23.0, 41.0, 25.0, 25.0, 17.0,
];
const WEIGHT: [f64; 74] = [
    2930.0, 3350.0, 2640.0, 3250.0, 4080.0, 3670.0, 2230.0, 3280.0, 3880.0, 3400.0, 4330.0, 3900.0,
    4290.0, 2110.0, 3690.0, 3180.0, 3220.0, 2750.0, 3430.0, 2120.0, 3600.0, 3600.0, 3740.0, 1800.0,
    2650.0, 4840.0, 4720.0, 3830.0, 2580.0, 4060.0, 3720.0, 3370.0, 4130.0, 2830.0, 4060.0, 3310.0,
    3300.0, 3690.0, 3370.0, 2730.0, 4030.0, 3260.0, 1800.0, 2200.0, 2520.0, 3330.0, 3700.0, 3470.0,
    3210.0, 3200.0, 3420.0, 2690.0, 2830.0, 2070.0, 2650.0, 2370.0, 2020.0, 2280.0, 2750.0, 2130.0,
    2240.0, 1760.0, 1980.0, 3420.0, 1830.0, 2050.0, 2410.0, 2200.0, 2670.0, 2160.0, 2040.0, 1930.0,
    1990.0, 3170.0,
];
const GEAR: [f64; 74] = [
    3.58, 2.53, 3.08, 2.93, 2.41, 2.73, 2.87, 2.93, 2.93, 3.08, 2.28, 2.19, 2.24, 2.93, 2.56, 2.73,
    2.73, 2.73, 2.56, 3.54, 2.47, 2.47, 2.94, 3.15, 3.08, 2.47, 2.47, 2.47, 2.73, 2.75, 2.26, 2.43,
    2.75, 3.08, 2.41, 2.93, 2.93, 2.73, 3.08, 2.73, 2.41, 3.05, 2.97, 3.37, 3.54, 3.23, 2.73, 3.08,
    2.93, 2.93, 3.08, 2.73, 3.2, 3.7, 3.64, 3.89, 3.7, 3.54, 3.55, 3.37, 3.05, 3.3, 3.73, 3.58,
    3.72, 3.81, 3.06, 3.21, 3.05, 3.74, 3.78, 3.78, 3.78, 2.98,
];
const FOREIGN: [f64; 74] = [
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0,
    0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0,
    1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0,
];
const REP78: [f64; 74] = [
    3.0,
    3.0,
    f64::NAN,
    3.0,
    4.0,
    3.0,
    f64::NAN,
    3.0,
    3.0,
    3.0,
    3.0,
    2.0,
    3.0,
    3.0,
    4.0,
    3.0,
    2.0,
    2.0,
    3.0,
    5.0,
    2.0,
    2.0,
    2.0,
    4.0,
    3.0,
    3.0,
    3.0,
    3.0,
    4.0,
    4.0,
    3.0,
    3.0,
    4.0,
    3.0,
    4.0,
    3.0,
    3.0,
    4.0,
    3.0,
    1.0,
    3.0,
    3.0,
    5.0,
    3.0,
    f64::NAN,
    2.0,
    4.0,
    1.0,
    3.0,
    3.0,
    f64::NAN,
    2.0,
    5.0,
    3.0,
    4.0,
    4.0,
    5.0,
    4.0,
    4.0,
    3.0,
    5.0,
    4.0,
    4.0,
    f64::NAN,
    3.0,
    5.0,
    5.0,
    5.0,
    5.0,
    4.0,
    5.0,
    4.0,
    4.0,
    5.0,
];

fn pair_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"])
}

fn tuna() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("x", &TUNA_X)
            .numeric("y", &TUNA_Y),
    )
}

fn auto() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("price", &PRICE)
            .numeric("mpg", &MPG)
            .numeric("weight", &WEIGHT)
            .numeric("gear", &GEAR)
            .numeric("foreign", &FOREIGN)
            .numeric("rep78", &REP78),
    )
}

fn auto_request(id: &str, first: &str, second: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("first", &[first])
        .with_role("second", &[second])
}

/// Foreign cars of the Stata examples, optionally restricted to mpg <= 24 (`spearman` manual).
fn foreign(mpg_at_most_24: bool) -> (Vec<f64>, Vec<f64>) {
    let mut x = Vec::new();
    let mut y = Vec::new();
    for i in 0..74 {
        if FOREIGN[i] == 1.0 && (!mpg_at_most_24 || MPG[i] <= 24.0) {
            x.push(MPG[i]);
            y.push(GEAR[i]);
        }
    }
    (x, y)
}

/// Stata `[R] correlate` on the automobile data (n = 74); price-rep78 is pairwise (n = 69).
#[test]
fn pearson_auto_stata() {
    let found = pearson(&PRICE, &MPG);
    assert_close(found.r, -0.468596688195, 1e-9);
    assert_printed(found.r, "-0.4686");
    assert_close(found.p, 0.000025461312, 1e-6);
    assert_printed(pearson(&PRICE, &WEIGHT).r, "0.5386");
    assert_printed(pearson(&MPG, &WEIGHT).r, "-0.8072");
    assert_printed(pearson(&PRICE, &FOREIGN).r, "0.0487");
    assert_close(pearson(&PRICE, &FOREIGN).p, 0.680185088255, 1e-9);
    assert_printed(pearson(&MPG, &FOREIGN).r, "0.3934");
    assert_printed(pearson(&WEIGHT, &FOREIGN).r, "-0.5928");

    let pairs: Vec<(f64, f64)> = PRICE
        .iter()
        .zip(&REP78)
        .filter(|(_, y)| !y.is_nan())
        .map(|(x, y)| (*x, *y))
        .collect();
    assert_eq!(pairs.len(), 69);
    let (xs, ys): (Vec<f64>, Vec<f64>) = pairs.iter().copied().unzip();
    let found = pearson(&xs, &ys);
    assert_close(found.r, 0.006553272543, 1e-9);
    assert_printed(found.r, "0.0066");
    assert_close(found.p, 0.957380020700, 1e-9);
    assert_printed(found.p, "0.9574");
}

/// Fisher interval on the tuna data (computed from the definition; R prints only r and p).
#[test]
fn pearson_tuna_run() {
    let result = run(&tuna(), &pair_request(PEARSON));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "r")[0], 0.571181557564, 1e-9);
    assert_close(numbers(tests, "ci_lower")[0], -0.149742633037, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.895579461839, 1e-9);
    assert_close(numbers(tests, "df")[0], 7.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.108173054349, 1e-9);
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 9.0, 1e-12);
}

/// Pairwise deletion uses the 69 cars with a repair record.
#[test]
fn pearson_pairwise_missing() {
    let result = run(&auto(), &auto_request(PEARSON, "price", "rep78"));
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 69.0, 1e-12);
    assert_close(numbers(cases, "missing")[0], 5.0, 1e-12);
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "r")[0], "0.0066");
    assert_printed(numbers(tests, "p")[0], "0.9574");
}

/// Listwise deletion completes every involved variable for every pair.
#[test]
fn pearson_listwise_missing() {
    let request = MethodRequest::new(PEARSON, "ds-1")
        .with_role("first", &["price", "mpg"])
        .with_role("second", &["rep78", "foreign"])
        .with_option("missing", "listwise");
    let result = run(&auto(), &request);
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "n"), [69.0, 69.0]);
}

/// SciPy manual example: (1 2 3 4 5, 5 6 7 8 7) has a tied y.
#[test]
fn spearman_scipy_example() {
    let found = spearman(
        &[1.0, 2.0, 3.0, 4.0, 5.0],
        &[5.0, 6.0, 7.0, 8.0, 7.0],
        false,
        false,
    );
    assert_close(found.rho, 0.8207826816681233, 1e-12);
}

/// Tuna data: rho = 0.6 exactly; the exact permutation p-value is 35126/362880.
#[test]
fn spearman_tuna_exact() {
    let found = spearman(&TUNA_X, &TUNA_Y, true, false);
    assert_close(found.rho, 0.6, 1e-12);
    assert_close(found.p_t, 0.087622829041, 1e-9);
    assert_close(found.p_exact.expect("exact"), 35126.0 / 362880.0, 1e-12);

    let result = run(&tuna(), &pair_request(SPEARMAN));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "p")[0], 35126.0 / 362880.0, 1e-12);
    assert_close(numbers(tests, "p_exact")[0], 35126.0 / 362880.0, 1e-12);
    assert_eq!(texts(tests, "method"), ["exact permutation"]);
    // Bonett-Wright interval: variance (1 + rho^2/2) / (n - 3) on the Fisher scale.
    assert_close(numbers(tests, "ci_lower")[0], -0.174244069778, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.915797879013, 1e-9);
}

/// Stata `[R] spearman` prints rho = 0.4880642, Prob = 0.0222 (n = 22) and, on the
/// mpg <= 24 subset (n = 11), rho = 0.5636, Prob = 0.0722, exact enumerated p = 0.0747.
#[test]
fn spearman_stata_beta_examples() {
    let (x, y) = foreign(false);
    let found = spearman(&x, &y, false, true);
    assert_close(found.rho, 0.488064237873, 1e-9);
    assert_printed(found.rho, "0.4880642");
    assert_close(found.p_beta.expect("beta"), 0.022187800529, 1e-9);
    assert_printed(found.p_beta.unwrap(), "0.0222");
    assert_close(found.p_t, 0.021198750156, 1e-9);

    let (x, y) = foreign(true);
    let found = spearman(&x, &y, true, true);
    assert_close(found.rho, 0.563584043391, 1e-9);
    assert_printed(found.rho, "0.5636");
    assert_close(found.p_beta.expect("beta"), 0.072173116873, 1e-9);
    assert_printed(found.p_beta.unwrap(), "0.0722");
    assert_close(found.p_t, 0.070983701530, 1e-9);
    assert_close(found.p_exact.expect("exact"), 2980992.0 / 39916800.0, 1e-12);
    assert_printed(found.p_exact.unwrap(), "0.0747");
}

/// The Stata profile headlines the beta approximation; SPSS headlines the t approximation.
#[test]
fn spearman_profile_headlines() {
    let (x, y) = foreign(true);
    let data = dataset(DatasetBuilder::new().numeric("x", &x).numeric("y", &y));
    let stata = run(&data, &pair_request(SPEARMAN).with_profile(Profile::Stata));
    let tests = table(&stata, "tests");
    assert_close(numbers(tests, "p")[0], 0.072173116873, 1e-9);
    assert_eq!(texts(tests, "method"), ["Stata moment-beta approximation"]);
    assert!(numbers(tests, "p_exact")[0].is_nan());

    let spss = run(&data, &pair_request(SPEARMAN).with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert_close(numbers(tests, "p")[0], 0.070983701530, 1e-9);
    assert_eq!(texts(tests, "method"), ["t approximation"]);
}

/// Tuna data: S = 16, Var(S) = 92; R prints the greater-tail exact p 0.05972 and the
/// greater-tail normal p 0.04765 (no correction); SciPy's exact test agrees.
#[test]
fn kendall_tuna_exact() {
    let found = kendall_tau_b(&TUNA_X, &TUNA_Y, false, true);
    assert_eq!(found.s, 16);
    assert_close(found.tau_b, 0.444444444444, 1e-12);
    assert_close(found.variance, 92.0, 1e-12);
    assert_close(found.p_exact.expect("exact"), 0.119438932981, 1e-9);
    assert_close(found.p_normal, 0.095292838023, 1e-9);
    assert_close(
        kendall_tau_b(&TUNA_X, &TUNA_Y, true, false).p_normal,
        0.117850895021,
        1e-9,
    );

    // Neutral headlines the exact value; Stata headlines the corrected normal value;
    // SPSS headlines the uncorrected normal value. The interval is Bonett-Wright's.
    let neutral = run(&tuna(), &pair_request(KENDALL));
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "tau_b")[0], 0.444444444444, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.119438932981, 1e-9);
    assert_close(numbers(tests, "ci_lower")[0], -0.101329099576, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.784585811772, 1e-9);
    let stata = run(&tuna(), &pair_request(KENDALL).with_profile(Profile::Stata));
    assert_close(
        numbers(table(&stata, "tests"), "p")[0],
        0.117850895021,
        1e-9,
    );
    let spss = run(&tuna(), &pair_request(KENDALL).with_profile(Profile::Spss));
    assert_close(numbers(table(&spss, "tests"), "p")[0], 0.095292838023, 1e-9);
}

/// SciPy manual tied example: tau-b -0.47140452079103173, p 0.2827454599327748.
#[test]
fn kendall_scipy_tied_example() {
    let x = [12.0, 2.0, 1.0, 12.0, 2.0];
    let y = [1.0, 4.0, 7.0, 1.0, 0.0];
    let found = kendall_tau_b(&x, &y, false, false);
    assert_eq!(found.s, -4);
    assert_close(found.tau_b, -0.47140452079103173, 1e-12);
    assert_close(found.variance, 208.0 / 15.0, 1e-12);
    assert_close(found.p_normal, 0.2827454599327748, 1e-12);
    assert!(found.p_exact.is_none());
    assert_close(
        kendall_tau_b(&x, &y, true, false).p_normal,
        0.420456664513,
        1e-9,
    );
}

/// Stata `[R] pcorr` example: price partialled on mpg, weight, foreign (df = 70).
#[test]
fn partial_stata_pcorr() {
    let cases = [
        (
            "mpg",
            ["weight", "foreign"],
            0.035170428911,
            0.294439080756,
            0.769293806369,
        ),
        (
            "weight",
            ["mpg", "foreign"],
            0.548825536709,
            5.493002862074,
            0.000000599118,
        ),
        (
            "foreign",
            ["mpg", "weight"],
            0.540160541879,
            5.370141911854,
            0.000000972173,
        ),
    ];
    for (second, controls, expected_r, expected_t, expected_p) in cases {
        let request = MethodRequest::new(PARTIAL, "ds-1")
            .with_role("first", &["price"])
            .with_role("second", &[second])
            .with_role("controls", &controls);
        let result = run(&auto(), &request);
        let tests = table(&result, "tests");
        assert_close(numbers(tests, "r")[0], expected_r, 1e-9);
        assert_close(numbers(tests, "t")[0], expected_t, 1e-9);
        assert_close(numbers(tests, "df")[0], 70.0, 1e-12);
        assert_close(numbers(tests, "p")[0], expected_p, 1e-6);
    }
    // Printed values (4 decimals / significance).
    let request = MethodRequest::new(PARTIAL, "ds-1")
        .with_role("first", &["price"])
        .with_role("second", &["mpg"])
        .with_role("controls", &["weight", "foreign"]);
    let printed = run(&auto(), &request);
    let tests = table(&printed, "tests");
    assert_printed(numbers(tests, "r")[0], "0.0352");
    assert_printed(numbers(tests, "p")[0], "0.7693");
}

/// With one control the residual correlation is the textbook three-correlation identity.
#[test]
fn partial_one_control_identity() {
    let x = [1.0, 2.0, 4.0, 4.0, 6.0, 7.0, 9.0];
    let y = [2.0, 1.0, 3.0, 5.0, 4.0, 8.0, 7.0];
    let z = [3.0, 1.0, 2.0, 6.0, 5.0, 4.0, 8.0];
    let r_xy = pearson(&x, &y).r;
    let r_xz = pearson(&x, &z).r;
    let r_yz = pearson(&y, &z).r;
    let identity = (r_xy - r_xz * r_yz) / ((1.0 - r_xz * r_xz) * (1.0 - r_yz * r_yz)).sqrt();
    let found = partial(&x, &y, &[&z]);
    assert_close(found.r, identity, 1e-12);
    assert_close(found.df, 4.0, 1e-12);
    assert_eq!(found.controls, 1);
}

/// A constant variable, a single pair, and weighted cases leave no coefficient.
#[test]
fn bivariate_undefined_cases() {
    let constant = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 1.0, 1.0, 1.0])
            .numeric("y", &[1.0, 2.0, 3.0, 4.0]),
    );
    let found = run(&constant, &pair_request(PEARSON));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "r")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
    let found = run(&constant, &pair_request(KENDALL));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "tau_b")[0].is_nan());

    let one = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0])
            .numeric("y", &[2.0]),
    );
    let found = run(&one, &pair_request(SPEARMAN));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "rho")[0].is_nan());

    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 3.0, 4.0])
            .numeric("y", &[2.0, 3.0, 5.0, 4.0])
            .numeric("w", &[2.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let found = run(&weighted, &pair_request(PEARSON));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "r")[0].is_nan());
    let found = run(&weighted, &pair_request(KENDALL));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "tau_b")[0].is_nan());
}

/// Perfect linear relation: r = 1, p = 0, the interval collapses; with n = 3 there is no
/// Fisher interval but the test still runs.
#[test]
fn pearson_perfect_and_tiny() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("y", &[3.0, 5.0, 7.0, 9.0, 11.0]),
    );
    let found = run(&data, &pair_request(PEARSON));
    let tests = table(&found, "tests");
    assert_close(numbers(tests, "r")[0], 1.0, 1e-12);
    assert!(numbers(tests, "p")[0] >= 0.0 && numbers(tests, "p")[0] < 1e-12);
    assert_close(numbers(tests, "ci_lower")[0], 1.0, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], 1.0, 1e-12);

    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 3.0])
            .numeric("y", &[1.0, 2.0, 4.0]),
    );
    let found = run(&data, &pair_request(PEARSON));
    let tests = table(&found, "tests");
    assert!(numbers(tests, "r")[0].is_finite());
    assert!(numbers(tests, "ci_lower")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_finite());
}

/// Perfect monotone relations fall outside the Bonett-Wright ranges; the bootstrap
/// interval of a perfect relation is the point itself.
#[test]
fn rank_bootstrap_intervals() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0])
            .numeric("y", &[2.0, 4.0, 6.0, 8.0, 10.0, 12.0, 14.0, 16.0]),
    );
    let found = run(&data, &pair_request(SPEARMAN));
    let tests = table(&found, "tests");
    assert_close(numbers(tests, "rho")[0], 1.0, 1e-12);
    let (lower, upper) = (numbers(tests, "ci_lower")[0], numbers(tests, "ci_upper")[0]);
    assert!(
        lower >= 0.999 && upper <= 1.0 && lower <= upper,
        "{lower}..{upper}"
    );

    let found = run(&data, &pair_request(KENDALL));
    let tests = table(&found, "tests");
    assert_close(numbers(tests, "tau_b")[0], 1.0, 1e-12);
    let (lower, upper) = (numbers(tests, "ci_lower")[0], numbers(tests, "ci_upper")[0]);
    assert!(
        lower >= 0.999 && upper <= 1.0 && lower <= upper,
        "{lower}..{upper}"
    );
}

/// A control that explains a variable exactly leaves zero residuals: no coefficient.
#[test]
fn partial_degenerate_control() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[3.0, 5.0, 7.0, 9.0, 11.0, 13.0])
            .numeric("y", &[2.0, 1.0, 4.0, 3.0, 6.0, 5.0])
            .numeric("z", &[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]),
    );
    let request = MethodRequest::new(PARTIAL, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"])
        .with_role("controls", &["z"]);
    let found = run(&data, &request);
    let tests = table(&found, "tests");
    assert!(numbers(tests, "r")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
}

/// Structural validation of the requests.
#[test]
fn corr_validation() {
    let data = tuna();
    let self_pair = MethodRequest::new(PEARSON, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["x"]);
    assert_eq!(issues(&data, &self_pair), ["E_INVALID_REQUEST"]);

    let uneven = MethodRequest::new(SPEARMAN, "ds-1")
        .with_role("first", &["x", "y"])
        .with_role("second", &["y"]);
    assert_eq!(issues(&data, &uneven), ["E_INVALID_REQUEST"]);

    let no_control = MethodRequest::new(PARTIAL, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"]);
    assert_eq!(issues(&data, &no_control), ["E_INVALID_REQUEST"]);

    let control_is_first = MethodRequest::new(PARTIAL, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"])
        .with_role("controls", &["x"]);
    assert_eq!(issues(&data, &control_is_first), ["E_INVALID_REQUEST"]);

    let control_twice = MethodRequest::new(PARTIAL, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"])
        .with_role("controls", &["y", "y"]);
    assert!(!issues(&data, &control_twice).is_empty());
}

/// Three small integer vectors of equal length, as floats.
fn small_triples() -> impl Strategy<Value = (Vec<f64>, Vec<f64>, Vec<f64>)> {
    prop::collection::vec((-9_i64..=9, -9_i64..=9, -9_i64..=9), 5..12).prop_map(|rows| {
        let (mut x, mut y, mut z) = (Vec::new(), Vec::new(), Vec::new());
        for (a, b, c) in rows {
            x.push(a as f64);
            y.push(b as f64);
            z.push(c as f64);
        }
        (x, y, z)
    })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, ..ProptestConfig::default() })]

    /// Positive rescaling leaves Pearson's r unchanged; reversing one variable flips it.
    #[test]
    fn pearson_affine_invariance((x, y, _z) in small_triples()) {
        let base = pearson(&x, &y);
        let moved_x: Vec<f64> = x.iter().map(|v| 3.0 * v + 7.0).collect();
        let moved_y: Vec<f64> = y.iter().map(|v| -2.0 * v + 5.0).collect();
        let moved = pearson(&moved_x, &moved_y);
        if base.r.is_finite() {
            prop_assert!((moved.r + base.r).abs() <= 1e-12 * (1.0 + base.r.abs()));
        } else {
            prop_assert!(moved.r.is_nan());
        }
    }

    /// Spearman's rho is invariant under strictly increasing transformations (the cube).
    #[test]
    fn spearman_monotone_invariance((x, y, _z) in small_triples()) {
        let base = spearman(&x, &y, false, false).rho;
        let cube = |v: &Vec<f64>| v.iter().map(|t| t * t * t).collect::<Vec<f64>>();
        let moved = spearman(&cube(&x), &cube(&y), false, false).rho;
        if base.is_finite() {
            prop_assert!((moved - base).abs() <= 1e-12 * (1.0 + base.abs()));
        } else {
            prop_assert!(moved.is_nan());
        }
    }

    /// Concordance is symmetric: swapping the variables leaves S and tau-b unchanged.
    #[test]
    fn kendall_symmetry((x, y, _z) in small_triples()) {
        let base = kendall_tau_b(&x, &y, false, false);
        let swapped = kendall_tau_b(&y, &x, false, false);
        prop_assert_eq!(swapped.s, base.s);
        if base.tau_b.is_finite() {
            prop_assert!((swapped.tau_b - base.tau_b).abs() <= 1e-12 * (1.0 + base.tau_b.abs()));
        } else {
            prop_assert!(swapped.tau_b.is_nan());
        }
    }

    /// The one-control partial correlation matches the three-correlation identity.
    #[test]
    fn partial_identity_property((x, y, z) in small_triples()) {
        let found = partial(&x, &y, &[&z]);
        if found.r.is_finite() {
            let r_xy = pearson(&x, &y).r;
            let r_xz = pearson(&x, &z).r;
            let r_yz = pearson(&y, &z).r;
            let identity = (r_xy - r_xz * r_yz) / ((1.0 - r_xz * r_xz) * (1.0 - r_yz * r_yz)).sqrt();
            prop_assert!((found.r - identity).abs() <= 1e-12 * (1.0 + identity.abs()));
        }
    }
}
