use proptest::prelude::*;
use stat_contract::{ChartKind, MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_math::distribution::{Continuous, NoncentralT};
use stat_methods_basics::means::{
    Alternative, Approximation, Group, one, pooled as pooled_test, unequal,
};
use stat_methods_basics::sample::Sample;
use stat_methods_basics::standardized::{
    Effect, average, correction, glass, noncentrality, one_sample, pooled,
};

use crate::{
    assert_close, assert_printed, charts, dataset, issues, mpg, numbers, repeated, run, table,
    texts,
};

const ONE: &str = "general.ttest.one_sample";
const INDEPENDENT: &str = "general.ttest.independent";
const PAIRED: &str = "general.ttest.paired";

/// Stata data set `fuel`: the same 12 cars without and with an additive.
const PLAIN: [f64; 12] = [
    20.0, 23.0, 21.0, 25.0, 18.0, 17.0, 18.0, 24.0, 20.0, 24.0, 23.0, 19.0,
];
const TREATED: [f64; 12] = [
    24.0, 25.0, 21.0, 22.0, 23.0, 18.0, 17.0, 28.0, 24.0, 27.0, 21.0, 23.0,
];

/// Extra hours of sleep of ten patients with two drugs (Student 1908), `sleep` in R.
const SLEEP: [[f64; 10]; 2] = [
    [0.7, -1.6, -0.2, -1.2, -0.1, 3.4, 3.7, 0.8, 0.0, 2.0],
    [1.9, 0.8, 1.1, 0.1, -0.1, 4.4, 5.5, 1.6, 4.6, 3.4],
];

fn group(n: f64, mean: f64, sd: f64) -> Group {
    Group {
        n,
        mean,
        variance: sd * sd,
    }
}

fn group_of(values: &[f64]) -> Group {
    let moments = Sample::new(values.to_vec(), None).moments();
    Group {
        n: moments.n,
        mean: moments.mean,
        variance: moments.variance,
    }
}

#[track_caller]
fn assert_effect(effect: Effect, value: &str, lower: &str, upper: &str) {
    assert_printed(effect.value, value);
    assert_printed(effect.lower, lower);
    assert_printed(effect.upper, upper);
}

/// Two groups as the variables `x` and `g`, with codes 0 and 1.
fn grouped(a: &[f64], b: &[f64]) -> DatasetBuilder {
    let codes = [vec![0.0; a.len()], vec![1.0; b.len()]].concat();
    DatasetBuilder::new()
        .numeric("x", &[a, b].concat())
        .numeric("g", &codes)
}

fn independent() -> MethodRequest {
    MethodRequest::new(INDEPENDENT, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
}

fn columns(a: &[f64], b: &[f64]) -> DatasetBuilder {
    DatasetBuilder::new().numeric("a", a).numeric("b", b)
}

fn paired() -> MethodRequest {
    MethodRequest::new(PAIRED, "ds-1")
        .with_role("first", &["a"])
        .with_role("second", &["b"])
}

fn one_request() -> MethodRequest {
    MethodRequest::new(ONE, "ds-1").with_role("variables", &["x"])
}

/// Stata manual, `ttest mpg==20`.
#[test]
fn one_sample_against_twenty_miles_per_gallon() {
    let data = dataset(DatasetBuilder::new().numeric("x", &mpg()));
    let request = one_request().with_option("test_value", 20.0);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    for (key, printed) in [
        ("estimate", "21.2973"),
        ("se", "0.6725511"),
        ("ci_lower", "19.9569"),
        ("ci_upper", "22.63769"),
        ("t", "1.9289"),
        ("df", "73"),
        ("p", "0.0576"),
        ("difference", "1.2973"),
    ] {
        assert_printed(numbers(tests, key)[0], printed);
    }
    for (alternative, p) in [("less", "0.9712"), ("greater", "0.0288")] {
        let result = run(
            &data,
            &request.clone().with_option("alternative", alternative),
        );
        assert_printed(numbers(table(&result, "tests"), "p")[0], p);
    }
    assert_eq!(charts(&result)[0].chart_kind, ChartKind::Qq);
}

/// Stata manual, `ttesti 24 62.6 15.8 75`.
#[test]
fn one_sample_from_summary_statistics() {
    let sunspots = one(group(24.0, 62.6, 15.8));
    assert_printed(sunspots.se, "3.225161");
    assert_printed(sunspots.t(75.0), "-3.8448");
    let (lower, upper) = sunspots.limits(Alternative::TwoSided, 0.05);
    assert_printed(lower, "55.92825");
    assert_printed(upper, "69.27175");
    assert_printed(sunspots.p(75.0, Alternative::Less), "0.0004");
    assert_printed(sunspots.p(75.0, Alternative::TwoSided), "0.0008");
}

/// Stata manual, `ttest mpg, by(treated)` and the same with `welch`.
#[test]
fn two_samples_of_cars() {
    let data = dataset(grouped(&PLAIN, &TREATED));
    let request = independent()
        .with_option("variances", "both")
        .with_option("df", "welch");
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(
        texts(tests, "variances"),
        ["Unequal (Welch)", "Equal (Student)"]
    );
    assert_eq!(texts(tests, "contrast")[0], "(g = 0) - (g = 1)");
    for (key, welch, student) in [
        ("estimate", "-1.75", "-1.75"),
        ("se", "1.225518", "1.225518"),
        ("ci_lower", "-4.28369", "-4.291568"),
        ("ci_upper", "0.7836902", "0.7915684"),
        ("t", "-1.4280", "-1.4280"),
        ("df", "23.2465", "22"),
        ("p", "0.1666", "0.1673"),
    ] {
        let found = numbers(tests, key);
        assert_printed(found[0], welch);
        assert_printed(found[1], student);
    }
    let less = run(&data, &request.with_option("alternative", "less"));
    let p = numbers(table(&less, "tests"), "p");
    assert_printed(p[0], "0.0833");
    assert_printed(p[1], "0.0837");
    assert_eq!(charts(&result).len(), 1);
}

/// `t.test` of R for the sleep data. The Welch test ignores the pairs.
#[test]
fn sleep_with_and_without_pairs() {
    let result = run(&dataset(grouped(&SLEEP[0], &SLEEP[1])), &independent());
    let tests = table(&result, "tests");
    for (key, printed) in [
        ("t", "-1.8608"),
        ("df", "17.776"),
        ("p", "0.07939"),
        ("ci_lower", "-3.3654832"),
        ("ci_upper", "0.2054832"),
    ] {
        assert_printed(numbers(tests, key)[0], printed);
    }
    let result = run(&dataset(columns(&SLEEP[0], &SLEEP[1])), &paired());
    let tests = table(&result, "tests");
    for (key, printed) in [
        ("estimate", "-1.58"),
        ("t", "-4.0621"),
        ("df", "9"),
        ("p", "0.002833"),
        ("ci_lower", "-2.4598858"),
        ("ci_upper", "-0.7001142"),
    ] {
        assert_printed(numbers(tests, key)[0], printed);
    }
}

/// Stata manual, `ttest mpg1==mpg2`.
#[test]
fn pairs_of_cars() {
    let result = run(&dataset(columns(&PLAIN, &TREATED)), &paired());
    let tests = table(&result, "tests");
    for (key, printed) in [
        ("estimate", "-1.75"),
        ("se", "0.7797144"),
        ("t", "-2.2444"),
        ("df", "11"),
        ("p", "0.0463"),
        ("ci_lower", "-3.46614"),
        ("ci_upper", "-0.0338602"),
    ] {
        assert_printed(numbers(tests, key)[0], printed);
    }
    let effects = table(&result, "effects");
    assert_printed(numbers(effects, "unit")[0], "2.70101");
    // The root of the average variance is the pooled standard deviation of equal groups.
    assert_printed(numbers(effects, "estimate")[2], "-0.5829654");
    assert!(numbers(effects, "ci_lower")[2].is_nan());
    let statistics = table(&result, "statistics");
    assert_eq!(texts(statistics, "variable"), ["a", "b"]);
    assert_printed(numbers(statistics, "se")[1], "0.9384465");
    let kinds: Vec<ChartKind> = charts(&result)
        .iter()
        .map(|chart| chart.chart_kind)
        .collect();
    assert_eq!(kinds, [ChartKind::Generic, ChartKind::Qq]);
}

/// Stata manual, `esize unpaired mpg1==mpg2` and `esizei 30 13 2.74 30 11 2.24`; Stata blog (2013),
/// `esizei 15 70 12.5 15 80 7`.
#[test]
fn effect_sizes_with_equal_variances() {
    let (a, b) = (group_of(&PLAIN), group_of(&TREATED));
    let d = pooled(a, b, 22.0, 0.05);
    assert_effect(d, "-0.5829654", "-1.394934", "0.2416105");
    assert_effect(d.corrected(22.0), "-0.5628243", "-1.34674", "0.2332631");

    let (a, b) = (group(30.0, 13.0, 2.74), group(30.0, 11.0, 2.24));
    let d = pooled(a, b, 58.0, 0.05);
    assert_effect(d, "0.7991948", "0.2695509", "1.322465");
    assert_effect(d.corrected(58.0), "0.7888081", "0.2660477", "1.305277");

    let (a, b) = (group(15.0, 70.0, 12.5), group(15.0, 80.0, 7.0));
    let d = pooled(a, b, 28.0, 0.05);
    assert_effect(d, "-0.9871279", "-1.739873", "-0.2187839");
    assert_effect(d.corrected(28.0), "-0.9604084", "-1.692779", "-0.2128619");
    let first = glass(a, b, a, b, true, 0.05);
    assert_effect(first, "-0.8", "-1.561417", "-0.0143276");
}

/// `esize twosample mpg, by(foreign) unequal` of Stata for the data set `auto`, printed by Shaw.
#[test]
fn effect_sizes_with_unequal_variances() {
    let american = [
        (12.0, 2),
        (14.0, 5),
        (15.0, 2),
        (16.0, 4),
        (17.0, 2),
        (18.0, 7),
        (19.0, 8),
        (20.0, 3),
        (21.0, 3),
        (22.0, 5),
        (24.0, 3),
        (25.0, 1),
        (26.0, 2),
        (28.0, 2),
        (29.0, 1),
        (30.0, 1),
        (34.0, 1),
    ];
    let foreign = [
        14.0, 17.0, 17.0, 18.0, 18.0, 21.0, 21.0, 23.0, 23.0, 23.0, 24.0, 25.0, 25.0, 25.0, 25.0,
        26.0, 28.0, 30.0, 31.0, 35.0, 35.0, 41.0,
    ];
    let request = independent()
        .with_profile(Profile::Stata)
        .with_option("variances", "unequal");
    let result = run(&dataset(grouped(&repeated(&american), &foreign)), &request);
    assert_printed(numbers(table(&result, "tests"), "df")[0], "30.5463");
    let effects = table(&result, "effects");
    let columns = ["estimate", "ci_lower", "ci_upper"].map(|key| numbers(effects, key));
    for (row, printed) in [
        ["-0.9234449", "-1.466436", "-0.3679697"],
        ["-0.9137865", "-1.451098", "-0.364121"],
        ["-1.042693", "-1.576083", "-0.5004845"],
        ["-0.7480963", "-1.287558", "-0.1938573"],
    ]
    .into_iter()
    .enumerate()
    {
        for (column, printed) in columns.iter().zip(printed) {
            assert_printed(column[row], printed);
        }
    }
}

/// SPSS output printed by Peter (2024), sections 8.6 and 9.4.
#[test]
fn effect_sizes_of_spss() {
    let (a, b) = (group(5.0, 2.0, 1.58114), group(5.0, 0.0, 1.58114));
    let d = pooled(a, b, 8.0, 0.05);
    assert_effect(d, "1.2649", "-0.147", "2.615");
    assert_effect(d.corrected(8.0), "1.1418", "-0.133", "2.361");
    assert_printed(d.corrected(8.0).unit, "1.75156");
    assert_effect(glass(a, b, b, a, true, 0.05), "1.2649", "-0.285", "2.716");

    let d = one_sample(group(10.0, 0.2, 1.61933), 0.0, 0.05);
    assert_effect(d, "0.124", "-0.502", "0.742");
    assert_effect(d.corrected(9.0), "0.113", "-0.459", "0.679");
    assert_printed(d.corrected(9.0).unit, "1.77194");
}

/// NIST e-Handbook 7.3.1, assembly times.
#[test]
fn assembly_times() {
    let old = [
        32.0, 37.0, 35.0, 28.0, 41.0, 44.0, 35.0, 31.0, 34.0, 38.0, 42.0,
    ];
    let new = [36.0, 31.0, 30.0, 31.0, 34.0, 36.0, 29.0, 32.0, 31.0];
    let result = run(&dataset(grouped(&old, &new)), &independent());
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "t")[0], "2.269");
    assert_printed(numbers(tests, "df")[0], "15.53");
}

/// SPSS output for 15 pairs of an older and a younger child, printed in a course note.
#[test]
fn pairs_of_children() {
    let older = [
        9.0, 12.0, 9.0, 11.0, 14.0, 10.0, 9.0, 8.0, 12.0, 11.0, 11.0, 9.0, 5.0, 13.0, 10.0,
    ];
    let younger = [
        14.0, 15.0, 10.0, 11.0, 15.0, 8.0, 10.0, 8.0, 14.0, 15.0, 8.0, 10.0, 9.0, 12.0, 12.0,
    ];
    let request = paired().with_profile(Profile::Spss);
    let result = run(&dataset(columns(&older, &younger)), &request);
    let tests = table(&result, "tests");
    for (key, printed) in [
        ("t", "-2.073"),
        ("df", "14"),
        ("p", "0.057"),
        ("ci_lower", "-2.44183"),
        ("ci_upper", "0.04183"),
    ] {
        assert_printed(numbers(tests, key)[0], printed);
    }
    let effects = table(&result, "effects");
    let columns = ["estimate", "ci_lower", "ci_upper"].map(|key| numbers(effects, key));
    for (row, printed) in [["-0.535", "-1.070", "0.016"], ["-0.506", "-1.011", "0.015"]]
        .into_iter()
        .enumerate()
    {
        for (column, printed) in columns.iter().zip(printed) {
            assert_printed(column[row], printed);
        }
    }
}

/// `Gamma(df / 2) / (sqrt(df / 2) Gamma((df - 1) / 2))` in closed form, and its expansion
/// `1 - 3 / (4 df) - 7 / (32 df^2)` for large `df`.
#[test]
fn correction_is_exact() {
    let pi = std::f64::consts::PI;
    assert_close(correction(2.0), 1.0 / pi.sqrt(), 1e-15);
    assert_close(correction(3.0), (pi / 6.0).sqrt(), 1e-15);
    assert_close(correction(4.0), (2.0 / pi).sqrt(), 1e-15);
    let df = 1e7;
    assert_close(
        correction(df),
        1.0 - 0.75 / df - 7.0 / (32.0 * df * df),
        1e-15,
    );
    assert!(correction(1.0).is_nan());
}

#[test]
fn profiles_choose_the_tests() {
    let data = dataset(grouped(&PLAIN, &TREATED));
    for (profile, tests) in [
        (Profile::Neutral, &["Unequal (Welch)"][..]),
        (Profile::Spss, &["Unequal (Welch)", "Equal (Student)"]),
        (Profile::Stata, &["Equal (Student)"]),
    ] {
        let result = run(&data, &independent().with_profile(profile));
        assert_eq!(texts(table(&result, "tests"), "variances"), tests);
    }
}

#[test]
fn one_sided_tests_have_one_limit() {
    let data = dataset(columns(&PLAIN, &TREATED));
    let result = run(&data, &paired().with_option("alternative", "less"));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "ci_lower")[0].is_nan());
    assert_printed(numbers(tests, "p")[0], "0.0232");
    let note = "95% CI, lower limit: a one-sided interval has no limit on this side.";
    assert!(tests.notes.iter().any(|x| x == note), "{:?}", tests.notes);
}

#[test]
fn a_reversed_difference_changes_its_sign() {
    let data = dataset(grouped(&PLAIN, &TREATED));
    let plain = run(&data, &independent());
    let reversed = run(&data, &independent().with_option("reverse", true));
    for (id, key) in [("tests", "t"), ("effects", "estimate")] {
        let (a, b) = (
            numbers(table(&plain, id), key),
            numbers(table(&reversed, id), key),
        );
        assert_eq!(a[0], -b[0]);
    }
    let lower = numbers(table(&reversed, "tests"), "ci_lower")[0];
    assert_eq!(lower, -numbers(table(&plain, "tests"), "ci_upper")[0]);
    let contrast = texts(table(&reversed, "tests"), "contrast")[0];
    assert_eq!(contrast, "(g = 1) - (g = 0)");
}

/// Weights count as repeated cases, and incomplete pairs do not count.
#[test]
fn weights_and_missing_values() {
    let a = [1.0, 2.0, 4.0, f64::NAN, 7.0];
    let b = [2.0, 1.0, 7.0, 3.0, f64::NAN];
    let counts = [2.0, 3.0, 1.0, 4.0, 1.0];
    let weighted = dataset(columns(&a, &b).numeric("n", &counts).weight("n"));
    let result = run(&weighted, &paired());
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "n"), [6.0]);
    assert_eq!(numbers(cases, "missing"), [5.0]);
    let (a, b) = (
        [1.0, 1.0, 2.0, 2.0, 2.0, 4.0],
        [2.0, 2.0, 1.0, 1.0, 1.0, 7.0],
    );
    let plain = run(&dataset(columns(&a, &b)), &paired());
    let r = numbers(table(&plain, "cases"), "r")[0];
    assert_close(numbers(cases, "r")[0], r, 1e-14);
    for key in ["estimate", "se", "t", "df", "p", "ci_lower"] {
        let repeated = numbers(table(&plain, "tests"), key)[0];
        assert_close(numbers(table(&result, "tests"), key)[0], repeated, 1e-13);
    }
}

#[test]
fn data_without_variation_have_no_test() {
    let has = |table: &stat_contract::Table, reason: &str| {
        assert!(
            table.notes.iter().any(|note| note.contains(reason)),
            "{:?}",
            table.notes
        );
    };
    // All differences are 0.1 in exact arithmetic.
    let a = [0.3, 0.4, 1.1, 5.7];
    let b = [0.2, 0.3, 1.0, 5.6];
    let result = run(&dataset(columns(&a, &b)), &paired());
    let tests = table(&result, "tests");
    assert!(numbers(tests, "t")[0].is_nan());
    has(tests, "the values differ only by rounding");

    let result = run(
        &dataset(grouped(&[2.0, 2.0], &[3.0, 3.0, 3.0])),
        &independent(),
    );
    has(table(&result, "tests"), "the values do not vary");
    assert_eq!(numbers(table(&result, "tests"), "estimate"), [-1.0]);

    // One case has no variance, but the pooled test exists.
    let request = independent().with_option("variances", "both");
    let result = run(&dataset(grouped(&[2.0], &[3.0, 4.0, 6.0])), &request);
    let t = numbers(table(&result, "tests"), "t");
    assert!(t[0].is_nan() && t[1].is_finite());
    has(
        table(&result, "tests"),
        "each group needs at least two cases",
    );

    let result = run(
        &dataset(DatasetBuilder::new().numeric("x", &[1.0, 2.0])),
        &one_request(),
    );
    let estimates = numbers(table(&result, "effects"), "estimate");
    assert!(estimates[0].is_finite() && estimates[1].is_nan());
    has(table(&result, "effects"), "needs more than two cases");
}

#[test]
fn requests_that_make_no_sense() {
    let three = DatasetBuilder::new()
        .numeric("x", &[1.0, 2.0, 3.0])
        .numeric("g", &[1.0, 2.0, 3.0]);
    assert_eq!(
        issues(&dataset(three), &independent()),
        ["E_INVALID_REQUEST"]
    );
    let data = dataset(columns(&PLAIN, &TREATED));
    let same = MethodRequest::new(PAIRED, "ds-1")
        .with_role("first", &["a"])
        .with_role("second", &["a"]);
    assert_eq!(issues(&data, &same), ["E_INVALID_REQUEST"]);
    let uneven = MethodRequest::new(PAIRED, "ds-1")
        .with_role("first", &["a", "b"])
        .with_role("second", &["b"]);
    assert_eq!(issues(&data, &uneven), ["E_INVALID_REQUEST"]);
}

fn values() -> impl Strategy<Value = Vec<f64>> {
    prop::collection::vec((-1000_i32..1000).prop_map(|x| f64::from(x) / 8.0), 2..25)
}

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * (1.0 + a.abs().max(b.abs()))
}

proptest! {
    #[test]
    fn tests_do_not_depend_on_scale_or_shift(
        a in values(),
        b in values(),
        scale in 0.01..100.0_f64,
        shift in -100.0..100.0_f64,
    ) {
        let change = |x: &[f64]| group_of(&x.iter().map(|x| scale * x + shift).collect::<Vec<_>>());
        let (first, second) = (group_of(&a), group_of(&b));
        prop_assume!(first.variance > 0.0 && second.variance > 0.0);
        let (other, another) = (change(&a), change(&b));
        let two = Alternative::TwoSided;
        for (x, y) in [
            (pooled_test(first, second), pooled_test(other, another)),
            (
                unequal(first, second, Approximation::Satterthwaite),
                unequal(other, another, Approximation::Satterthwaite),
            ),
        ] {
            prop_assert!(close(x.t(0.0), y.t(0.0)) && close(x.df, y.df));
            prop_assert!(close(x.p(0.0, two), y.p(0.0, two)));
            let sides = x.p(0.0, Alternative::Less) + x.p(0.0, Alternative::Greater);
            prop_assert!(close(sides, 1.0));
        }
        let welch = unequal(first, second, Approximation::Satterthwaite);
        let least = first.n.min(second.n) - 1.0;
        let most = first.n + second.n - 2.0;
        prop_assert!(welch.df >= least * (1.0 - 1e-12) && welch.df <= most * (1.0 + 1e-12));
    }

    /// The interval of the difference and that of the effect size reject zero when the test does.
    #[test]
    fn intervals_agree_with_the_test(a in values(), b in values(), alpha in 0.01..0.4_f64) {
        let (first, second) = (group_of(&a), group_of(&b));
        prop_assume!(first.variance > 0.0 && second.variance > 0.0);
        let test = unequal(first, second, Approximation::Satterthwaite);
        let p = test.p(0.0, Alternative::TwoSided);
        prop_assume!((p - alpha).abs() > 1e-7);
        let (lower, upper) = test.limits(Alternative::TwoSided, alpha);
        prop_assert_eq!(p < alpha, lower > 0.0 || upper < 0.0);
        let (d, _) = average(first, second, Approximation::Satterthwaite, alpha);
        prop_assert!(d.lower < d.value && d.value < d.upper, "{:?}", d);
        prop_assert_eq!(p < alpha, d.lower > 0.0 || d.upper < 0.0);
        let test = pooled_test(first, second);
        let p = test.p(0.0, Alternative::TwoSided);
        prop_assume!((p - alpha).abs() > 1e-7);
        let d = pooled(first, second, test.df, alpha);
        prop_assert_eq!(p < alpha, d.lower > 0.0 || d.upper < 0.0);
    }

    #[test]
    fn noncentrality_limits_put_t_at_the_tails(
        t in -40.0..40.0_f64,
        df in 1.0..500.0_f64,
        alpha in 0.001..0.9_f64,
    ) {
        let (lower, upper) = noncentrality(t, df, alpha);
        let law = |delta: f64| NoncentralT::new(df, delta).expect("valid").tails(t);
        prop_assert!((law(lower).upper / (alpha / 2.0) - 1.0).abs() < 1e-9);
        prop_assert!((law(upper).lower / (alpha / 2.0) - 1.0).abs() < 1e-9);
    }
}

// --------------------------------------------------------------- C-204 (P2)

const TOST: &str = "general.ttest.equivalence_tost";
const ONE_PROPORTION_Z: &str = "general.ttest.one_proportion_z";
const TWO_PROPORTIONS_Z: &str = "general.ttest.two_proportions_z";
const EXACT_BINOMIAL: &str = "general.ttest.exact_binomial_test";
const VARIANCE_RATIO: &str = "general.ttest.variance_ratio_f";
const HOTELLING: &str = "general.ttest.hotelling_t2";

fn tost_request() -> MethodRequest {
    MethodRequest::new(TOST, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
        .with_option("lower_bound", -0.5)
        .with_option("upper_bound", 0.5)
}

/// statsmodels `ttost_ind` on the `sleep` data (Python twin, docs/literature/ttest.md).
#[test]
fn equivalence_tost_sleep() {
    let data = dataset(grouped(&SLEEP[0], &SLEEP[1]));
    let result = run(&data, &tost_request());
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "difference")[0], -1.58, 1e-12);
    assert_close(numbers(tests, "p_tost")[0], 0.8901099612514477, 1e-12);
    assert_close(numbers(tests, "df")[0], 17.776473516178495, 1e-12);
    assert_close(
        numbers(tests, "t_lower")[0],
        -1.271_948_446_130_253_5,
        1e-12,
    );
    assert_close(numbers(tests, "t_upper")[0], -2.4496784888434515, 1e-12);
    let pooled = run(
        &data,
        &tost_request()
            .with_option("variances", "equal")
            .with_option("lower_bound", -3.0)
            .with_option("upper_bound", 3.0),
    );
    let tests = table(&pooled, "tests");
    assert_close(numbers(tests, "p_tost")[0], 0.05587089329269379, 1e-12);
    assert_close(numbers(tests, "df")[0], 18.0, 1e-12);
    assert_close(numbers(tests, "t_lower")[0], 1.6723766606527417, 1e-12);
    assert_close(numbers(tests, "t_upper")[0], -5.394003595626447, 1e-12);
}

/// SciPy F values for the `fuel` variances (Python twin).
#[test]
fn variance_ratio_fuel() {
    let data = dataset(grouped(&PLAIN, &TREATED));
    let request = MethodRequest::new(VARIANCE_RATIO, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "p")[0], 0.5724753821114466, 1e-12);
    assert_close(numbers(tests, "df1")[0], 11.0, 1e-12);
    assert_close(numbers(tests, "df2")[0], 11.0, 1e-12);
    let ratio = numbers(tests, "ratio")[0];
    assert_close(ratio, 7.454545454545454 / 10.568181818181818, 1e-12);
    // With equal degrees of freedom the F quantiles are reciprocal, so the
    // product of the limits is the squared ratio.
    let lo = numbers(tests, "ci_lower")[0];
    let hi = numbers(tests, "ci_upper")[0];
    assert_close(lo * hi, ratio * ratio, 1e-12);
    let shifted = run(&data, &request.clone().with_option("null_ratio", 0.5));
    let f = numbers(table(&shifted, "tests"), "f")[0];
    assert_close(f, 2.0 * ratio, 1e-12);
}

fn outcome(successes: usize, failures: usize) -> Vec<Option<&'static str>> {
    let mut values = vec![Some("S"); successes];
    values.extend(vec![Some("F"); failures]);
    values
}

fn proportion_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("variables", &["y"])
        .with_option("success", "value")
        .with_option("success_value", "S")
}

/// R `prop.test(73, 86, p = 0.9, correct = FALSE)` (Python twin).
#[test]
fn one_proportion_z_against_r() {
    let data = dataset(DatasetBuilder::new().text("y", &outcome(73, 13)));
    let request = proportion_request(ONE_PROPORTION_Z).with_option("null_proportion", 0.9);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    let z = numbers(tests, "z")[0];
    assert_close(z * z, 2.501291989664086, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.113752943640092, 1e-12);
    assert_close(numbers(tests, "ci_lower")[0], 0.758364348004061, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], 0.9094787701686766, 1e-12);
}

/// statsmodels `proportions_ztest` and `confint_proportions_2indep` (Python twin).
#[test]
fn two_proportions_z_against_statsmodels() {
    let mut y = outcome(5, 78);
    y.extend(outcome(12, 87));
    let mut g = vec![Some("A"); 83];
    g.extend(vec![Some("B"); 99]);
    let data = dataset(DatasetBuilder::new().text("y", &y).text("g", &g));
    let request = proportion_request(TWO_PROPORTIONS_Z).with_role("group", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "z")[0], -1.4078304151258787, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.15918129181156992, 1e-12);
    assert_close(
        numbers(tests, "difference")[0],
        5.0 / 83.0 - 12.0 / 99.0,
        1e-12,
    );
    assert_close(numbers(tests, "ci_lower")[0], -0.14315020978794332, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], 0.021207895074544264, 1e-12);
}

/// R `binom.test(51, 235, 1/6)` for the three alternatives (Python twin).
#[test]
fn exact_binomial_against_r() {
    let data = dataset(DatasetBuilder::new().text("y", &outcome(51, 184)));
    let base = proportion_request(EXACT_BINOMIAL).with_option("null_proportion", 1.0 / 6.0);
    for (alternative, p, lo, hi) in [
        ("less", 0.982022657605858, 0.0, 0.2659460862574313),
        ("greater", 0.02654424571169085, 0.17352527780651994, 1.0),
        (
            "two-sided",
            0.0437479701823997,
            0.1660633298083073,
            0.2752683640289254,
        ),
    ] {
        let result = run(&data, &base.clone().with_option("alternative", alternative));
        let tests = table(&result, "tests");
        assert_close(numbers(tests, "p")[0], p, 1e-12);
        assert_close(numbers(tests, "ci_lower")[0], lo, 1e-12);
        assert_close(numbers(tests, "ci_upper")[0], hi, 1e-12);
    }
}

/// Hand data, 10 by 3 (Python twin, NumPy).
#[test]
fn hotelling_t2_hand_data() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[3.0, 4.0, 5.0, 4.0, 6.0, 5.0, 7.0, 6.0, 5.0, 4.0])
            .numeric("y", &[5.0, 6.0, 6.0, 7.0, 8.0, 7.0, 9.0, 8.0, 6.0, 5.0])
            .numeric("z", &[2.0, 3.0, 2.0, 4.0, 3.0, 5.0, 4.0, 6.0, 3.0, 2.0]),
    );
    let request = MethodRequest::new(HOTELLING, "ds-1").with_role("variables", &["x", "y", "z"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "t2")[0], 279.6240786240788, 1e-12);
    assert_close(numbers(tests, "f")[0], 72.49513149513153, 1e-12);
    assert_close(numbers(tests, "p")[0], 1.2313279780010127e-05, 1e-12);
    assert_close(numbers(tests, "df1")[0], 3.0, 1e-12);
    assert_close(numbers(tests, "df2")[0], 7.0, 1e-12);
}

#[test]
fn hotelling_t2_singular_covariance_has_no_p() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("y", &[2.0, 4.0, 6.0, 8.0, 10.0])
            .numeric("z", &[3.0, 6.0, 9.0, 12.0, 15.0]),
    );
    let request = MethodRequest::new(HOTELLING, "ds-1").with_role("variables", &["x", "y", "z"]);
    let result = run(&data, &request);
    assert!(numbers(table(&result, "tests"), "p")[0].is_nan());
}
