use proptest::prelude::*;
use stat_contract::{ChartKind, MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_linalg::Matrix;
use stat_methods_basics::anderson_darling::anderson_darling;
use stat_methods_basics::box_m::box_m;
use stat_methods_basics::lilliefors::{abdi_molin, approximate_p, dallal_wilkinson, distance};
use stat_methods_basics::little_mcar::little_mcar;
use stat_methods_basics::mahalanobis_outliers::mahalanobis_squared;
use stat_methods_basics::mauchly_sphericity::mauchly;
use stat_methods_basics::sample::Sample;
use stat_methods_basics::shapiro_wilk::{Ties, shapiro_wilk};
use stat_methods_basics::variances::{bartlett, levene};

use crate::{
    assert_close, assert_printed, charts, dataset, issues, mpg, numbers, repeated, run, table,
    texts,
};

const SHAPIRO: &str = "general.assumptions.shapiro_wilk";
const LILLIEFORS: &str = "general.assumptions.ks_lilliefors";
const LEVENE: &str = "general.assumptions.levene";
const BARTLETT: &str = "general.assumptions.bartlett";
const ANDERSON: &str = "general.assumptions.anderson_darling";
const BROWN: &str = "general.assumptions.brown_forsythe";
const MAUCHLY: &str = "general.assumptions.mauchly_sphericity";
const BOXM: &str = "general.assumptions.box_m";
const MAHA: &str = "general.assumptions.mahalanobis_outliers";
const LITTLE: &str = "general.assumptions.little_mcar";

/// Rows of numbers as a data set with variables `x1`, `x2`, ...
fn by_rows(rows: &[&[f64]]) -> DatasetBuilder {
    let mut builder = DatasetBuilder::new();
    for j in 0..rows[0].len() {
        let column: Vec<f64> = rows.iter().map(|row| row[j]).collect();
        builder = builder.numeric(&format!("x{}", j + 1), &column);
    }
    builder
}

fn several_variables(id: &str, count: usize) -> MethodRequest {
    let names: Vec<String> = (1..=count).map(|j| format!("x{j}")).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    normality(id).with_role("variables", &names)
}

/// NIST `GEAR.DAT`: diameters of ten batches of ten gears.
const GEAR: [f64; 100] = [
    1.006, 0.996, 0.998, 1.000, 0.992, 0.993, 1.002, 0.999, 0.994, 1.000, 0.998, 1.006, 1.000,
    1.002, 0.997, 0.998, 0.996, 1.000, 1.006, 0.988, 0.991, 0.987, 0.997, 0.999, 0.995, 0.994,
    1.000, 0.999, 0.996, 0.996, 1.005, 1.002, 0.994, 1.000, 0.995, 0.994, 0.998, 0.996, 1.002,
    0.996, 0.998, 0.998, 0.982, 0.990, 1.002, 0.984, 0.996, 0.993, 0.980, 0.996, 1.009, 1.013,
    1.009, 0.997, 0.988, 1.002, 0.995, 0.998, 0.981, 0.996, 0.990, 1.004, 0.996, 1.001, 0.998,
    1.000, 1.018, 1.010, 0.996, 1.002, 0.998, 1.000, 1.006, 1.000, 1.002, 0.996, 0.998, 0.996,
    1.002, 1.006, 1.002, 0.998, 0.996, 0.995, 0.996, 1.004, 1.004, 0.998, 0.999, 0.991, 0.991,
    0.995, 0.984, 0.994, 0.997, 0.997, 0.991, 0.998, 1.004, 0.997,
];

fn normality(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_role("variables", &["x"])
}

fn comparison(id: &str) -> MethodRequest {
    normality(id).with_role("group", &["g"])
}

fn grouped(groups: &[&[f64]]) -> DatasetBuilder {
    let codes = groups.iter().enumerate();
    let codes: Vec<f64> = codes
        .flat_map(|(i, group)| vec![i as f64 + 1.0; group.len()])
        .collect();
    DatasetBuilder::new()
        .numeric("x", &groups.concat())
        .numeric("g", &codes)
}

fn sorted(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_unstable_by(f64::total_cmp);
    values
}

/// Values of R and of Shapiro and Wilk (1965), taken from the tests of SciPy.
#[test]
#[expect(clippy::approx_constant, reason = "3.14 is an observation")]
fn shapiro_wilk_reference_values() {
    let first = [
        0.11, 7.87, 4.61, 10.14, 7.95, 3.14, 0.46, 4.43, 0.21, 4.75, 0.71, 1.52, 3.24, 0.93, 0.42,
        4.97, 9.53, 4.55, 0.47, 6.66,
    ];
    let second = [
        1.36, 1.14, 2.92, 2.55, 1.46, 1.06, 5.27, -1.11, 3.48, 1.10, 0.88, -0.51, 1.46, 0.52, 6.20,
        1.69, 0.08, 3.67, 2.81, 3.49,
    ];
    let original = [
        0.139, 0.157, 0.175, 0.256, 0.344, 0.413, 0.503, 0.577, 0.614, 0.655, 0.954, 1.392, 1.557,
        1.648, 1.690, 1.994, 2.174, 2.206, 3.245, 3.510, 3.571, 4.354, 4.980, 6.084, 8.351,
    ];
    let three = [0.0, 3.39996924e-8, -6.35166875e-9];
    let cases: [(&[f64], &str, &str); 4] = [
        (&first, "0.900473", "0.042090"),
        (&second, "0.959027", "0.52460"),
        (&original, "0.83467", "0.00091"),
        (&three, "0.86468431705371", "0.2805581751566"),
    ];
    for (values, w, p) in cases {
        let data = dataset(DatasetBuilder::new().numeric("x", values));
        let result = run(&data, &normality(SHAPIRO));
        let tests = table(&result, "tests");
        assert_printed(numbers(tests, "w")[0], w);
        assert_printed(numbers(tests, "p")[0], p);
        assert_eq!(charts(&result)[0].chart_kind, ChartKind::Qq);
    }
}

/// `swilk` for the data set `auto`, printed by Cox (Statalist, February 2007). The p-value of the
/// repair record is .417606 here and .41760 there; its other three numbers agree.
#[test]
fn stata_averages_the_ranks_of_ties() {
    let repair = repeated(&[(1.0, 2), (2.0, 8), (3.0, 30), (4.0, 18), (5.0, 11)]);
    let headroom = repeated(&[
        (1.5, 4),
        (2.0, 13),
        (2.5, 14),
        (3.0, 13),
        (3.5, 15),
        (4.0, 10),
        (4.5, 4),
        (5.0, 1),
    ]);
    let count = |low: u32, counts: &[usize]| {
        let pairs = (low..).zip(counts).map(|(x, &n)| (f64::from(x), n));
        repeated(&pairs.collect::<Vec<_>>())
    };
    let trunk = count(
        5,
        &[1, 1, 3, 5, 4, 5, 8, 3, 4, 4, 5, 12, 8, 1, 0, 6, 2, 1, 1],
    );
    let turn = count(
        31,
        &[
            1, 1, 2, 6, 6, 9, 4, 3, 1, 6, 4, 7, 12, 3, 3, 3, 0, 2, 0, 0, 1,
        ],
    );
    for (values, printed) in [
        (mpg(), ["0.94821", "3.335", "2.627", "0.00430"]),
        (repair, ["0.98191", "1.100", "0.208", "0.4176"]),
        (headroom, ["0.98104", "1.221", "0.436", "0.33137"]),
        (trunk, ["0.97921", "1.339", "0.637", "0.26215"]),
        (turn, ["0.97113", "1.859", "1.353", "0.08803"]),
    ] {
        let data = dataset(DatasetBuilder::new().numeric("x", &values));
        let result = run(&data, &normality(SHAPIRO).with_profile(Profile::Stata));
        let tests = table(&result, "tests");
        for (key, printed) in ["w", "v", "z", "p"].into_iter().zip(printed) {
            assert_printed(numbers(tests, key)[0], printed);
        }
    }
}

/// Weights are repetitions, and what cannot be tested has a reason.
#[test]
fn shapiro_wilk_with_weights_and_without_a_result() {
    let counts = [3.0, 1.0, 2.0, 4.0, 2.0];
    let values = [1.0, 2.0, 4.0, 5.0, 9.0];
    let pairs: Vec<(f64, usize)> = values.into_iter().zip(counts.map(|n| n as usize)).collect();
    let weighted = DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("n", &counts)
        .weight("n");
    let plain = DatasetBuilder::new().numeric("x", &repeated(&pairs));
    let p = |builder: DatasetBuilder| {
        let result = run(&dataset(builder), &normality(SHAPIRO));
        numbers(table(&result, "tests"), "p")[0]
    };
    assert_eq!(p(weighted), p(plain));

    let fractions = DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("n", &[1.5, 2.0, 1.0, 1.0, 1.0])
        .weight("n");
    let many: Vec<f64> = (0..5001).map(f64::from).collect();
    for (builder, reason) in [
        (fractions, "W, V, z, p: whole case weights are needed."),
        (
            DatasetBuilder::new().numeric("x", &many),
            "W, V, z, p: valid for at most 5,000 cases.",
        ),
        (
            DatasetBuilder::new().numeric("x", &[2.0; 4]),
            "W, V, z, p: all values are equal.",
        ),
        (
            DatasetBuilder::new().numeric("x", &[2.0, 3.0]),
            "W, V, z, p: at least three cases are needed.",
        ),
    ] {
        let result = run(&dataset(builder), &normality(SHAPIRO));
        let tests = table(&result, "tests");
        assert!(
            tests.notes.iter().any(|note| note == reason),
            "{:?}",
            tests.notes
        );
    }
}

/// Abdi and Molin (2007), equations 10 to 14.
#[test]
fn lilliefors_example_of_the_approximation() {
    assert_close(abdi_molin(0.1030, 50.0), 0.19840103775379, 1e-12);
}

/// Both sides of each jump count. The distances follow from the normal distribution at -1, 0 and 1.
#[test]
fn lilliefors_distance_looks_at_both_sides_of_a_jump() {
    let below = 0.15865525393145707;
    let sample = Sample::new(vec![-1.0, 0.0, 1.0], Some(vec![1.0, 3.0, 1.0]));
    assert_close(distance(&sample, 0.0, 1.0), 0.3, 1e-14);
    let sample = Sample::new(vec![-1.0, 1.0], None);
    assert_close(distance(&sample, 0.0, 1.0), 0.5 - below, 1e-14);
}

/// Table 2 of Abdi and Molin (2007), from 100,000 simulated samples. Their approximation is good to
/// two decimals, except for five cases, where it misses their own table by up to .013.
#[test]
fn lilliefors_critical_values() {
    for (n, critical) in [
        (5.0, [0.2893, 0.3027, 0.3188, 0.3427, 0.3959]),
        (10.0, [0.2171, 0.2273, 0.2410, 0.2616, 0.3037]),
        (20.0, [0.1589, 0.1666, 0.1764, 0.1920, 0.2226]),
        (30.0, [0.1315, 0.1378, 0.1460, 0.1590, 0.1848]),
        (50.0, [0.1030, 0.1079, 0.1142, 0.1246, 0.1457]),
    ] {
        for (d, p) in critical.into_iter().zip([0.2, 0.15, 0.1, 0.05, 0.01]) {
            let found = approximate_p(d, n);
            let error = if n < 10.0 { 0.013 } else { 0.01 };
            assert!((found - p).abs() <= error, "n {n}, D {d}: {found}");
        }
    }
}

/// Values of the R package `nortest`, taken from the tests of statsmodels.
#[test]
fn lilliefors_values_of_r() {
    assert_close(
        dallal_wilkinson(0.0723390908786589, 202.0),
        0.01204113540102896,
        1e-10,
    );
    assert_close(
        dallal_wilkinson(0.301311621898024, 202.0),
        1.004305736618051e-51,
        1e-10,
    );
}

#[test]
fn lilliefors_simulation_agrees_with_the_approximation() {
    let data = dataset(DatasetBuilder::new().numeric("x", &GEAR[..40]));
    let request = normality(LILLIEFORS).with_option("simulations", 40_000);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    let p = numbers(tests, "p")[0];
    let simulated = numbers(tests, "monte_carlo_p")[0];
    assert!((p - simulated).abs() < 0.015, "{p} {simulated}");
    assert_eq!(result, run(&data, &request));

    // A sample as close to normal as possible.
    let scores = [-1.28, -0.67, -0.25, 0.25, 0.67, 1.28];
    let data = dataset(DatasetBuilder::new().numeric("x", &scores));
    let result = run(&data, &normality(LILLIEFORS));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "p")[0].is_nan());
    assert_eq!(tests.notes[0], "p: greater than .90.");
}

#[test]
fn normality_within_groups() {
    let data = dataset(grouped(&[&GEAR[..10], &GEAR[10..20]]));
    let request = normality(SHAPIRO).with_role("factors", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(texts(tests, "group"), ["g = 1", "g = 2"]);
    let direct = shapiro_wilk(&sorted(GEAR[10..20].to_vec()), Ties::Ignored).expect("a test");
    assert_eq!(numbers(tests, "p")[1], direct.p);
    let all = run(&data, &request.with_option("total", true));
    assert_eq!(numbers(table(&all, "tests"), "n"), [20.0, 10.0, 10.0]);
}

/// NIST 1.3.5.10 and 1.3.5.7. The expected values are exact for the data; NIST prints 1.705910 and
/// 20.78580.
#[test]
fn nist_gear_data() {
    let groups: Vec<&[f64]> = GEAR.chunks(10).collect();
    let data = dataset(grouped(&groups));
    let result = run(&data, &comparison(LEVENE));
    let tests = table(&result, "tests");
    let f = numbers(tests, "f");
    for (f, expected) in f.iter().zip([
        2.1594598564728726,
        1.7059176930009012,
        1.7059176930009012,
        2.1583940917386117,
    ]) {
        assert_close(*f, expected, 1e-10);
    }
    assert_eq!(numbers(tests, "df1"), [9.0; 4]);
    let df2 = numbers(tests, "df2");
    assert_eq!((df2[0], df2[1], df2[3]), (90.0, 90.0, 90.0));
    assert_close(df2[2], 56.964183130914456, 1e-10);
    let p = numbers(tests, "p");
    assert_printed(p[1], "0.0990829755522");
    assert!(p[2] > p[1]);
    assert_eq!(charts(&result).len(), 1);

    let result = run(&data, &comparison(BARTLETT));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "chi_squared")[0], 20.78587342806484, 1e-10);
    assert_printed(numbers(tests, "p")[0], "0.0136358632781");
    assert_eq!(numbers(tests, "df"), [9.0]);
    assert_eq!(numbers(table(&result, "cases"), "groups"), [10.0]);
}

#[test]
fn equal_variances_without_a_result() {
    // The distances from the centre of a pair are equal, although the centre is rounded.
    let pairs = dataset(grouped(&[&[0.1, 0.4], &[0.7, 1.9], &[3.3, 3.4]]));
    let result = run(&pairs, &comparison(LEVENE));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "f").iter().all(|f| f.is_nan()));
    let reason = "the distances from the centre do not vary within the groups.";
    assert!(tests.notes.iter().any(|note| note.ends_with(reason)));
    assert!(numbers(table(&run(&pairs, &comparison(BARTLETT)), "tests"), "p")[0] > 0.0);

    let single = dataset(grouped(&[&[1.0, 2.0, 4.0], &[7.0]]));
    let result = run(&single, &comparison(BARTLETT));
    assert!(numbers(table(&result, "tests"), "p")[0].is_nan());
    let result = run(&single, &comparison(LEVENE));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "p")[0] < 1.0);
    // Only the first group has an error term.
    assert_eq!(numbers(tests, "df2")[2], 2.0);

    let one = dataset(grouped(&[&[1.0, 2.0]]));
    assert_eq!(issues(&one, &comparison(LEVENE)), ["E_NOT_ENOUGH_OBS"]);
    let same = comparison(BARTLETT).with_role("group", &["x"]);
    assert_eq!(issues(&single, &same), ["E_INVALID_REQUEST"]);
}

#[test]
fn cases_without_a_group_are_missing() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &[1.0, 2.0, 4.0, f64::NAN, 5.0, 9.0, 3.0])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, f64::NAN]),
    );
    let result = run(&data, &comparison(LEVENE));
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "n"), [5.0]);
    assert_eq!(numbers(cases, "missing"), [2.0]);
    assert_eq!(numbers(table(&result, "groups"), "n"), [3.0, 2.0]);
}

/// Values on a grid, so that ties are common.
fn grid(least: usize) -> impl Strategy<Value = Vec<f64>> {
    prop::collection::vec((-30..30).prop_map(|x| f64::from(x) / 8.0), least..40)
}

fn close(a: f64, b: f64) -> bool {
    (a.is_nan() && b.is_nan()) || (a - b).abs() <= 1e-9 * (1.0 + b.abs())
}

proptest! {
    #[test]
    fn normality_does_not_depend_on_scale_shift_or_direction(
        values in grid(3),
        scale in 0.01..100.0_f64,
        shift in -100.0..100.0_f64,
    ) {
        let values = sorted(values);
        let change = |scale: f64| sorted(values.iter().map(|x| scale * x + shift).collect());
        let found = shapiro_wilk(&values, Ties::Ignored);
        prop_assert_eq!(found.is_none(), values[0] == values[values.len() - 1]);
        if let Some(found) = found {
            prop_assert!(found.w > 0.0 && found.w <= 1.0 && (0.0..=1.0).contains(&found.p));
            for scale in [scale, -scale] {
                let changed = shapiro_wilk(&change(scale), Ties::Ignored).expect("a test");
                prop_assert!(close(changed.w, found.w) && close(changed.p, found.p));
                prop_assert!(close(changed.v, found.v));
            }
            if let Some(averaged) = shapiro_wilk(&values, Ties::Averaged) {
                prop_assert!(averaged.w > 0.0 && averaged.w <= 1.0);
                if values.windows(2).all(|pair| pair[0] < pair[1]) {
                    prop_assert!(close(averaged.p, found.p));
                }
            }
            let d = |values: Vec<f64>| {
                let sample = Sample::new(values, None);
                let moments = sample.moments();
                distance(&sample, moments.mean, moments.sd)
            };
            let plain = d(values.clone());
            prop_assert!(plain >= 0.5 / values.len() as f64 && plain < 1.0);
            prop_assert!(close(d(change(scale)), plain) && close(d(change(-scale)), plain));
        }
    }

    #[test]
    fn lilliefors_p_falls_with_the_distance(n in 5_u32..3000, a in 0.0..1.0_f64, b in 0.0..1.0_f64) {
        let n = f64::from(n);
        // Between the smallest possible distance and one far in the tail.
        let d = |share: f64| 0.5 / n + share * (1.6 / n.sqrt() - 0.5 / n).min(0.9);
        let p = |d: f64| { let p = approximate_p(d, n); if p.is_nan() { 0.9 } else { p } };
        let (low, high) = (p(d(a.max(b))), p(d(a.min(b))));
        prop_assert!((0.0..=0.9).contains(&low) && low <= high, "{} {}", low, high);
    }

    #[test]
    fn variances_do_not_depend_on_scale_shift_or_order(
        groups in prop::collection::vec(grid(2), 2..6),
        scale in 0.01..100.0_f64,
        shift in -100.0..100.0_f64,
    ) {
        let test = |groups: &[Vec<f64>]| {
            let samples: Vec<Sample> = groups.iter().map(|x| Sample::new(x.clone(), None)).collect();
            let medians: Vec<f64> = samples.iter().map(Sample::median).collect();
            let cases: Vec<_> = groups.iter().map(|x| (x.as_slice(), None)).collect();
            let sizes: Vec<_> = samples.iter().map(|x| (x.n(), x.moments().variance)).collect();
            (levene(&cases, &medians), bartlett(&sizes))
        };
        let (plain, normal) = test(&groups);
        let mut changed: Vec<Vec<f64>> = groups
            .iter()
            .map(|x| x.iter().map(|x| shift - scale * x).collect())
            .collect();
        changed.reverse();
        let (other, other_normal) = test(&changed);
        prop_assert!(close(other.f, plain.f), "{:?} {:?}", other, plain);
        prop_assert!(close(other.adjusted_df2, plain.adjusted_df2));
        if plain.f.is_finite() {
            // Satterthwaite's value lies between the least and the total degrees of freedom.
            let least = groups.iter().map(Vec::len).min().unwrap_or(0) as f64 - 1.0;
            prop_assert!(plain.f >= 0.0 && plain.adjusted_df2 <= plain.df2 * (1.0 + 1e-12));
            prop_assert!(plain.adjusted_df2 >= least * (1.0 - 1e-12));
        }
        prop_assert_eq!(normal.is_some(), other_normal.is_some());
        if let (Some(a), Some(b)) = (normal, other_normal) {
            prop_assert!(close(a.statistic, b.statistic) && a.correction > 1.0 - 1e-12);
        }
    }

    /// With a weight for each case, the tests are those of the repeated cases.
    #[test]
    fn levene_takes_weights_as_repetitions(
        cases in prop::collection::vec(((-30..30).prop_map(f64::from), 1_u32..4, 0_usize..3), 6..40),
    ) {
        let part = |g: usize| cases.iter().filter(move |case| case.2 == g);
        let values: Vec<Vec<f64>> = (0..3).map(|g| part(g).map(|c| c.0).collect()).collect();
        let weights: Vec<Vec<f64>> = (0..3).map(|g| part(g).map(|c| f64::from(c.1)).collect()).collect();
        let many: Vec<Vec<f64>> = (0..3)
            .map(|g| part(g).flat_map(|c| vec![c.0; c.1 as usize]).collect())
            .collect();
        let centres = [1.0, -2.0, 0.5];
        let weighted: Vec<_> = values.iter().zip(&weights)
            .map(|(x, w)| (x.as_slice(), Some(w.as_slice()))).collect();
        let plain: Vec<_> = many.iter().map(|x| (x.as_slice(), None)).collect();
        let (a, b) = (levene(&weighted, &centres), levene(&plain, &centres));
        prop_assert!(close(a.f, b.f) && close(a.adjusted_df2, b.adjusted_df2), "{:?} {:?}", a, b);
        prop_assert!(close(a.df2, b.df2));
    }
}

/// The airquality data set of R (New York, May-September 1973): daily ozone, solar radiation,
/// wind, temperature, month and day for 153 days, with missing values as NaN.
fn airquality_columns() -> [Vec<f64>; 6] {
    let ozone: Vec<f64> = vec![
        41.0,
        36.0,
        12.0,
        18.0,
        f64::NAN,
        28.0,
        23.0,
        19.0,
        8.0,
        f64::NAN,
        7.0,
        16.0,
        11.0,
        14.0,
        18.0,
        14.0,
        34.0,
        6.0,
        30.0,
        11.0,
        1.0,
        11.0,
        4.0,
        32.0,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        23.0,
        45.0,
        115.0,
        37.0,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        29.0,
        f64::NAN,
        71.0,
        39.0,
        f64::NAN,
        f64::NAN,
        23.0,
        f64::NAN,
        f64::NAN,
        21.0,
        37.0,
        20.0,
        12.0,
        13.0,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        135.0,
        49.0,
        32.0,
        f64::NAN,
        64.0,
        40.0,
        77.0,
        97.0,
        97.0,
        85.0,
        f64::NAN,
        10.0,
        27.0,
        f64::NAN,
        7.0,
        48.0,
        35.0,
        61.0,
        79.0,
        63.0,
        16.0,
        f64::NAN,
        f64::NAN,
        80.0,
        108.0,
        20.0,
        52.0,
        82.0,
        50.0,
        64.0,
        59.0,
        39.0,
        9.0,
        16.0,
        78.0,
        35.0,
        66.0,
        122.0,
        89.0,
        110.0,
        f64::NAN,
        f64::NAN,
        44.0,
        28.0,
        65.0,
        f64::NAN,
        22.0,
        59.0,
        23.0,
        31.0,
        44.0,
        21.0,
        9.0,
        f64::NAN,
        45.0,
        168.0,
        73.0,
        f64::NAN,
        76.0,
        118.0,
        84.0,
        85.0,
        96.0,
        78.0,
        73.0,
        91.0,
        47.0,
        32.0,
        20.0,
        23.0,
        21.0,
        24.0,
        44.0,
        21.0,
        28.0,
        9.0,
        13.0,
        46.0,
        18.0,
        13.0,
        24.0,
        16.0,
        13.0,
        23.0,
        36.0,
        7.0,
        14.0,
        30.0,
        f64::NAN,
        14.0,
        18.0,
        20.0,
    ];
    let solar: Vec<f64> = vec![
        190.0,
        118.0,
        149.0,
        313.0,
        f64::NAN,
        f64::NAN,
        299.0,
        99.0,
        19.0,
        194.0,
        f64::NAN,
        256.0,
        290.0,
        274.0,
        65.0,
        334.0,
        307.0,
        78.0,
        322.0,
        44.0,
        8.0,
        320.0,
        25.0,
        92.0,
        66.0,
        266.0,
        f64::NAN,
        13.0,
        252.0,
        223.0,
        279.0,
        286.0,
        287.0,
        242.0,
        186.0,
        220.0,
        264.0,
        127.0,
        273.0,
        291.0,
        323.0,
        259.0,
        250.0,
        148.0,
        332.0,
        322.0,
        191.0,
        284.0,
        37.0,
        120.0,
        137.0,
        150.0,
        59.0,
        91.0,
        250.0,
        135.0,
        127.0,
        47.0,
        98.0,
        31.0,
        138.0,
        269.0,
        248.0,
        236.0,
        101.0,
        175.0,
        314.0,
        276.0,
        267.0,
        272.0,
        175.0,
        139.0,
        264.0,
        175.0,
        291.0,
        48.0,
        260.0,
        274.0,
        285.0,
        187.0,
        220.0,
        7.0,
        258.0,
        295.0,
        294.0,
        223.0,
        81.0,
        82.0,
        213.0,
        275.0,
        253.0,
        254.0,
        83.0,
        24.0,
        77.0,
        f64::NAN,
        f64::NAN,
        f64::NAN,
        255.0,
        229.0,
        207.0,
        222.0,
        137.0,
        192.0,
        273.0,
        157.0,
        64.0,
        71.0,
        51.0,
        115.0,
        244.0,
        190.0,
        259.0,
        36.0,
        255.0,
        212.0,
        238.0,
        215.0,
        153.0,
        203.0,
        225.0,
        237.0,
        188.0,
        167.0,
        197.0,
        183.0,
        189.0,
        95.0,
        92.0,
        252.0,
        220.0,
        230.0,
        259.0,
        236.0,
        259.0,
        238.0,
        24.0,
        112.0,
        237.0,
        224.0,
        27.0,
        238.0,
        201.0,
        238.0,
        14.0,
        139.0,
        49.0,
        20.0,
        193.0,
        145.0,
        191.0,
        131.0,
        223.0,
    ];
    let wind: Vec<f64> = vec![
        7.4, 8.0, 12.6, 11.5, 14.3, 14.9, 8.6, 13.8, 20.1, 8.6, 6.9, 9.7, 9.2, 10.9, 13.2, 11.5,
        12.0, 18.4, 11.5, 9.7, 9.7, 16.6, 9.7, 12.0, 16.6, 14.9, 8.0, 12.0, 14.9, 5.7, 7.4, 8.6,
        9.7, 16.1, 9.2, 8.6, 14.3, 9.7, 6.9, 13.8, 11.5, 10.9, 9.2, 8.0, 13.8, 11.5, 14.9, 20.7,
        9.2, 11.5, 10.3, 6.3, 1.7, 4.6, 6.3, 8.0, 8.0, 10.3, 11.5, 14.9, 8.0, 4.1, 9.2, 9.2, 10.9,
        4.6, 10.9, 5.1, 6.3, 5.7, 7.4, 8.6, 14.3, 14.9, 14.9, 14.3, 6.9, 10.3, 6.3, 5.1, 11.5, 6.9,
        9.7, 11.5, 8.6, 8.0, 8.6, 12.0, 7.4, 7.4, 7.4, 9.2, 6.9, 13.8, 7.4, 6.9, 7.4, 4.6, 4.0,
        10.3, 8.0, 8.6, 11.5, 11.5, 11.5, 9.7, 11.5, 10.3, 6.3, 7.4, 10.9, 10.3, 15.5, 14.3, 12.6,
        9.7, 3.4, 8.0, 5.7, 9.7, 2.3, 6.3, 6.3, 6.9, 5.1, 2.8, 4.6, 7.4, 15.5, 10.9, 10.3, 10.9,
        9.7, 14.9, 15.5, 6.3, 10.9, 11.5, 6.9, 13.8, 10.3, 10.3, 8.0, 12.6, 9.2, 10.3, 10.3, 16.6,
        6.9, 13.2, 14.3, 8.0, 11.5,
    ];
    let temp: Vec<f64> = vec![
        67.0, 72.0, 74.0, 62.0, 56.0, 66.0, 65.0, 59.0, 61.0, 69.0, 74.0, 69.0, 66.0, 68.0, 58.0,
        64.0, 66.0, 57.0, 68.0, 62.0, 59.0, 73.0, 61.0, 61.0, 57.0, 58.0, 57.0, 67.0, 81.0, 79.0,
        76.0, 78.0, 74.0, 67.0, 84.0, 85.0, 79.0, 82.0, 87.0, 90.0, 87.0, 93.0, 92.0, 82.0, 80.0,
        79.0, 77.0, 72.0, 65.0, 73.0, 76.0, 77.0, 76.0, 76.0, 76.0, 75.0, 78.0, 73.0, 80.0, 77.0,
        83.0, 84.0, 85.0, 81.0, 84.0, 83.0, 83.0, 88.0, 92.0, 92.0, 89.0, 82.0, 73.0, 81.0, 91.0,
        80.0, 81.0, 82.0, 84.0, 87.0, 85.0, 74.0, 81.0, 82.0, 86.0, 85.0, 82.0, 86.0, 88.0, 86.0,
        83.0, 81.0, 81.0, 81.0, 82.0, 86.0, 85.0, 87.0, 89.0, 90.0, 90.0, 92.0, 86.0, 86.0, 82.0,
        80.0, 79.0, 77.0, 79.0, 76.0, 78.0, 78.0, 77.0, 72.0, 75.0, 79.0, 81.0, 86.0, 88.0, 97.0,
        94.0, 96.0, 94.0, 91.0, 92.0, 93.0, 93.0, 87.0, 84.0, 80.0, 78.0, 75.0, 73.0, 81.0, 76.0,
        77.0, 71.0, 71.0, 78.0, 67.0, 76.0, 68.0, 82.0, 64.0, 71.0, 81.0, 69.0, 63.0, 70.0, 77.0,
        75.0, 76.0, 68.0,
    ];
    let month: Vec<f64> = vec![
        5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0,
        5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 5.0, 6.0, 6.0, 6.0, 6.0, 6.0,
        6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0,
        6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 6.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0,
        7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0, 7.0,
        7.0, 7.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0,
        8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 8.0, 9.0, 9.0, 9.0,
        9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0,
        9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0, 9.0,
    ];
    let day: Vec<f64> = vec![
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0,
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0,
        17.0, 18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 1.0,
        2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0,
        18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 1.0,
        2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0,
        18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0, 31.0, 1.0,
        2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0, 13.0, 14.0, 15.0, 16.0, 17.0,
        18.0, 19.0, 20.0, 21.0, 22.0, 23.0, 24.0, 25.0, 26.0, 27.0, 28.0, 29.0, 30.0,
    ];
    [ozone, solar, wind, temp, month, day]
}

/// Anderson-Darling values recomputed with SciPy 1.17.1 `anderson` (normal, interpolated); the
/// p-values are the Marsaglia-Tsang approximation, checked against Stephens's (1974) critical
/// values .561, .631, .752, .873, 1.035 at 15, 10, 5, 2.5, 1 percent.
#[expect(clippy::approx_constant, reason = "3.14 is an observation")]
#[test]
fn anderson_darling_reference_values() {
    let first = [
        0.11, 7.87, 4.61, 10.14, 7.95, 3.14, 0.46, 4.43, 0.21, 4.75, 0.71, 1.52, 3.24, 0.93, 0.42,
        4.97, 9.53, 4.55, 0.47, 6.66,
    ];
    let systolic = [
        120.0, 96.0, 100.0, 120.0, 140.0, 120.0, 165.0, 110.0, 119.0, 125.0, 133.0, 108.0, 110.0,
        119.0, 122.0, 122.0, 112.0, 122.0, 122.0, 122.0, 112.0, 122.0,
    ];
    let exponential = [
        1.5130770702796192,
        1.2363658615167143,
        1.2150792390330771,
        1.1745565615293285,
        1.6532818347441303,
        1.7877438547673914,
        0.2857309702359165,
        0.925067650706068,
        1.3324661158683704,
        0.04550775203872065,
        1.4477844807360514,
        0.4222547353968507,
        0.061120821458353534,
        1.1223440692871816,
        0.21234757858652556,
        0.8131562609310291,
        0.3458711213659802,
        0.510578899089754,
        3.20905843574737,
        0.17328459400772064,
        0.1862098152492536,
        0.15420806512997187,
        1.9400068788878495,
        0.5324417747092827,
        1.0863009382132578,
        1.8105202548222814,
        0.02973720123049986,
        0.3636217232886782,
        0.28269905569315396,
        1.3413570103185792,
    ];
    let cases: [(&[f64], f64, f64, f64); 3] = [
        (
            &first,
            0.6793295266405224,
            0.7086256124768949,
            0.06440888904038121,
        ),
        (
            &systolic,
            1.1862692941573165,
            1.2322249744578324,
            0.0033033091468756587,
        ),
        (
            &exponential,
            0.806004976360601,
            0.8281701132105174,
            0.03266124495167283,
        ),
    ];
    for (values, a2, adjusted, p) in cases {
        let data = dataset(DatasetBuilder::new().numeric("x", values));
        let result = run(&data, &normality(ANDERSON));
        let tests = table(&result, "tests");
        assert_close(numbers(tests, "a2")[0], a2, 1e-9);
        assert_close(numbers(tests, "adjusted")[0], adjusted, 1e-9);
        assert_close(numbers(tests, "p")[0], p, 1e-8);
        let direct = anderson_darling(&Sample::new(values.to_vec(), None)).expect("a test");
        assert_eq!(numbers(tests, "a2")[0], direct.a2);
        assert_eq!(numbers(tests, "p")[0], direct.p);
    }

    // Five cases is the smallest sample used.
    let five = [0.2, 0.9, 1.4, 2.2, 3.9];
    let data = dataset(DatasetBuilder::new().numeric("x", &five));
    let result = run(&data, &normality(ANDERSON));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "a2")[0], 0.2210157038209557, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.6641899974928842, 1e-8);

    // The statistic does not depend on location, scale or direction.
    let scaled: Vec<f64> = first.iter().map(|x| 7.0 - 3.0 * x).collect();
    let plain = anderson_darling(&Sample::new(first.to_vec(), None)).expect("a test");
    let moved = anderson_darling(&Sample::new(scaled, None)).expect("a test");
    assert_close(moved.a2, plain.a2, 1e-9);
    assert_close(moved.p, plain.p, 1e-8);
}

/// Weights are frequencies in the empirical distribution, grouped or expanded; the cases that
/// cannot be tested carry a reason.
#[test]
fn anderson_darling_weights_and_undefined_cases() {
    let values = [1.0, 2.0, 2.0, 3.5, 3.5, 3.5, 7.0, 9.0];
    let counts = [2.0, 1.0, 3.0, 1.0, 2.0, 1.0, 1.0, 2.0];
    let pairs: Vec<(f64, usize)> = values.into_iter().zip(counts.map(|n| n as usize)).collect();
    let weighted = DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("n", &counts)
        .weight("n");
    let plain = || DatasetBuilder::new().numeric("x", &repeated(&pairs));
    let p = |builder: DatasetBuilder| {
        let result = run(&dataset(builder), &normality(ANDERSON));
        numbers(table(&result, "tests"), "p")[0]
    };
    assert_eq!(p(weighted), p(plain()));
    assert_close(p(plain()), 0.004366987577, 1e-6);

    // Fractional weights enter the same grouped formula.
    let fractions = DatasetBuilder::new()
        .numeric("x", &[0.5, 1.5, 2.5, 4.0, 6.0, 9.5])
        .numeric("w", &[1.5, 0.5, 2.25, 1.0, 0.75, 3.0])
        .weight("w");
    let result = run(&dataset(fractions), &normality(ANDERSON));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "a2")[0], 0.586983786412, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.088759755958, 1e-8);

    for (values, reason) in [
        (&[1.0, 2.0, 3.0, 4.0][..], "at least five cases are needed."),
        (&[2.0; 8][..], "all values are equal."),
    ] {
        let data = dataset(DatasetBuilder::new().numeric("x", values));
        let result = run(&data, &normality(ANDERSON));
        let tests = table(&result, "tests");
        assert!(
            tests.notes.iter().any(|note| note.ends_with(reason)),
            "{:?}",
            tests.notes
        );
        assert!(numbers(tests, "a2")[0].is_nan());
    }
}

#[test]
fn anderson_darling_within_groups() {
    let data = dataset(grouped(&[&GEAR[..10], &GEAR[10..20]]));
    let request = normality(ANDERSON).with_role("factors", &["g"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(texts(tests, "group"), ["g = 1", "g = 2"]);
    let direct =
        anderson_darling(&Sample::new(sorted(GEAR[10..20].to_vec()), None)).expect("a test");
    assert_eq!(numbers(tests, "a2")[1], direct.a2);
}

/// Brown-Forsythe is the median row of Levene's test: the GEAR value is exact from the data, the
/// custom groups are recomputed with SciPy 1.17.1 `levene` (center 'median').
#[test]
fn brown_forsythe_values() {
    let groups: Vec<&[f64]> = GEAR.chunks(10).collect();
    let data = dataset(grouped(&groups));
    let result = run(&data, &comparison(BROWN));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "f")[0], 1.7059176930009012, 1e-10);
    assert_eq!(numbers(tests, "df1"), [9.0]);
    assert_eq!(numbers(tests, "df2"), [90.0]);
    assert_printed(numbers(tests, "p")[0], "0.0990829755522");
    assert_eq!(texts(tests, "centre"), ["Median"]);
    let levene_result = run(&data, &comparison(LEVENE));
    assert_eq!(
        numbers(tests, "f")[0],
        numbers(table(&levene_result, "tests"), "f")[1]
    );

    let custom = dataset(grouped(&[
        &[2.0, 3.0, 3.0, 4.0, 5.0, 5.0, 6.0, 7.0],
        &[10.0, 12.0, 13.0, 15.0, 17.0, 20.0],
        &[1.0, 1.5, 2.0, 2.5, 3.0, 9.0, 12.0],
    ]));
    let result = run(&custom, &comparison(BROWN));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "f")[0], 0.866681692680453, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.4371621220198806, 1e-8);
}

/// Mauchly values on data whose sample covariance is (to the printed digits) a chosen matrix;
/// the chi-square transformation, df, p and Huynh-Feldt epsilon are also verified against three
/// published worked examples with W = .261, .312, .644.
#[test]
fn mauchly_sphericity_values() {
    let data_a: &[&[f64]] = &[
        &[9.257759, 10.295385, 8.329640],
        &[7.526966, 10.840446, 9.499666],
        &[14.342308, 12.247862, 8.173487],
        &[10.046509, 9.024484, 8.394556],
        &[11.703840, 12.193381, 8.928350],
        &[8.081494, 8.968158, 7.706023],
        &[8.885124, 10.482472, 7.992966],
        &[8.364301, 13.248283, 9.440416],
        &[8.301314, 9.947416, 8.581514],
        &[11.968570, 11.496445, 10.716310],
        &[10.925855, 12.852649, 10.727049],
        &[10.595959, 10.403019, 9.510022],
    ];
    let result = run(&dataset(by_rows(data_a)), &several_variables(MAUCHLY, 3));
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "n"), [12.0]);
    assert_eq!(numbers(tests, "missing"), [0.0]);
    assert_close(numbers(tests, "w_stat")[0], 0.6918715830582197, 1e-9);
    assert_close(numbers(tests, "chi2")[0], 3.683549142006708, 1e-9);
    assert_eq!(numbers(tests, "df"), [2.0]);
    assert_close(numbers(tests, "p")[0], 0.15853584322602624, 1e-9);
    assert_close(numbers(tests, "epsilon_gg")[0], 0.7644509415504169, 1e-9);
    assert_close(numbers(tests, "epsilon_hf")[0], 0.8629845449516867, 1e-9);

    let data_b: &[&[f64]] = &[
        &[5.377997, 6.872859, 4.661265, 6.273999],
        &[2.691032, 5.950906, 7.309596, 9.261648],
        &[7.146979, 8.023295, 7.222257, 7.643972],
        &[2.744464, 5.894503, 6.923628, 8.518028],
        &[7.838150, 8.918300, 9.756396, 8.711478],
        &[2.501006, 2.054131, 5.577588, 6.973922],
        &[3.682246, 3.675003, 6.796951, 8.343293],
        &[5.549066, 6.389285, 7.186055, 6.259217],
        &[7.034719, 8.079425, 7.682988, 8.258028],
        &[4.147163, 3.831146, 7.185338, 6.876766],
        &[3.556803, 5.759674, 7.480808, 8.841234],
        &[10.063228, 6.038482, 5.997531, 8.326716],
        &[2.096535, 7.897577, 8.806910, 8.133183],
        &[2.674856, 6.244760, 4.853049, 7.649204],
        &[6.768139, 6.107488, 7.690340, 8.029876],
        &[9.003310, 6.738506, 7.199860, 9.146211],
        &[4.186762, 5.006126, 6.833416, 8.226568],
        &[2.937545, 4.518535, 6.836024, 8.526658],
    ];
    let result = run(&dataset(by_rows(data_b)), &several_variables(MAUCHLY, 4));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "w_stat")[0], 0.41847758188795575, 1e-9);
    assert_close(numbers(tests, "chi2")[0], 13.696130232613875, 1e-9);
    assert_eq!(numbers(tests, "df"), [5.0]);
    assert_close(numbers(tests, "p")[0], 0.0176593225723684, 1e-9);
    assert_close(numbers(tests, "epsilon_gg")[0], 0.6634032530585254, 1e-9);
    assert_close(numbers(tests, "epsilon_hf")[0], 0.7511491971234586, 1e-9);

    // Perfect sphericity: identity covariance gives W and both epsilons equal to 1.
    let sphere = mauchly(&Matrix::identity(3), 20.0).expect("a test");
    assert_close(sphere.w, 1.0, 1e-12);
    assert_close(sphere.epsilon_gg, 1.0, 1e-12);
    assert_close(sphere.epsilon_hf, 1.0, 1e-12);
    assert_close(sphere.p, 1.0, 1e-12);
    assert!(mauchly(&Matrix::zeros(3, 3), 20.0).is_none());
    assert!(mauchly(&Matrix::identity(3), 3.0).is_none());
    assert!(mauchly(&Matrix::identity(2), 20.0).is_none());

    // Two occasions cannot violate sphericity; the request itself is invalid.
    let two = dataset(by_rows(&[
        &[1.0, 2.0],
        &[3.0, 4.0],
        &[5.0, 7.0],
        &[8.0, 9.0],
    ]));
    assert_eq!(
        issues(&two, &several_variables(MAUCHLY, 2)),
        ["E_INVALID_REQUEST"]
    );
}

/// The covariance matrices and sample sizes of the Stata 14 example in the tests of statsmodels;
/// the second F form is anchored on values computed in R (statsmodels main tests).
#[test]
fn box_m_reference_values() {
    let cov_m = Matrix::from_rows(
        4,
        4,
        &[
            5.192540322580645,
            4.545362903225806,
            6.522177419354839,
            5.25,
            4.545362903225806,
            13.184475806451612,
            6.76008064516129,
            6.266129032258064,
            6.522177419354839,
            6.76008064516129,
            28.673387096774192,
            14.46774193548387,
            5.25,
            6.266129032258064,
            14.46774193548387,
            16.64516129032258,
        ],
    )
    .expect("a matrix");
    let cov_f = Matrix::from_rows(
        4,
        4,
        &[
            9.13608870967742,
            7.549395161290322,
            4.86391129032258,
            4.151209677419355,
            7.549395161290322,
            18.60383064516129,
            10.224798387096774,
            5.445564516129032,
            4.86391129032258,
            10.224798387096774,
            30.039314516129032,
            13.493951612903226,
            4.151209677419355,
            5.445564516129032,
            13.493951612903226,
            27.995967741935484,
        ],
    )
    .expect("a matrix");
    let found = box_m(&[cov_m, cov_f], &[32.0, 32.0]).expect("a test");
    assert_close(found.chi2, 13.55075120374669, 1e-9);
    assert_eq!(found.df, 10.0);
    assert_close(found.chi2_p, 0.1944866419800838, 1e-6);
    assert_close(found.f, 1.354282822767436, 1e-9);
    assert_close(found.df2, 18377.68924302788, 1e-9);
    assert_close(found.f_p, 0.1949865290585139, 1e-6);

    // The form F = a2 M / (a1 (b - M)) requires M below its bound b.
    let s1 = Matrix::from_rows(2, 2, &[2.0, 0.6, 0.6, 1.0]).expect("a matrix");
    let s2 = Matrix::from_rows(2, 2, &[1.2, -0.3, -0.3, 1.5]).expect("a matrix");
    for (sizes, f, df2, p) in [
        (
            [20.0, 20.0],
            1.98568960651292,
            259920.000000014,
            0.113720517966170,
        ),
        (
            [20.0, 22.0],
            2.08925356145195,
            420219.241638119,
            0.0992871514342143,
        ),
    ] {
        let found = box_m(&[s1.clone(), s2.clone()], &sizes).expect("a test");
        assert_close(found.f, f, 1e-9);
        assert_close(found.df2, df2, 1e-9);
        assert_close(found.f_p, p, 1e-8);
    }
    let univariate = |variances: &[f64]| {
        variances
            .iter()
            .map(|v| Matrix::from_rows(1, 1, &[*v]).expect("a matrix"))
            .collect::<Vec<_>>()
    };
    let found = box_m(&univariate(&[0.3, 0.25, 3.1]), &[8.0, 8.0, 8.0]).expect("a test");
    assert_close(found.f, 6.81714400500355, 1e-9);
    assert_close(found.df2, 992.25, 1e-9);
    assert_close(found.f_p, 0.00114685456736568, 1e-8);
    let found = box_m(&univariate(&[1.0, 10.0]), &[5.0, 5.0]).expect("a test");
    assert_close(found.f, 4.00202458155484, 1e-9);
    assert_close(found.df2, 192.0, 1e-9);
    assert_close(found.f_p, 0.0468545812771873, 1e-8);

    // M = 19.337 reaches past the bound b = 18: F is infinite and p is 0.
    let found = box_m(&univariate(&[1.0, 1e9]), &[2.0, 2.0]).expect("a test");
    assert_close(found.statistic, 19.336971477826523, 1e-9);
    assert!(found.f.is_infinite());
    assert_eq!(found.f_p, 0.0);
    assert!(box_m(&univariate(&[1.0]), &[5.0]).is_none());
    assert!(box_m(&univariate(&[1.0, 2.0]), &[1.0, 5.0]).is_none());
}

/// End to end on grouped raw data; values recomputed with an independent Python implementation.
#[test]
fn box_m_on_grouped_data() {
    let groups: [&[(f64, f64)]; 3] = [
        &[
            (3.0, 5.0),
            (4.0, 6.0),
            (5.0, 6.0),
            (4.0, 7.0),
            (6.0, 8.0),
            (5.0, 7.0),
            (7.0, 9.0),
            (6.0, 8.0),
        ],
        &[
            (2.0, 3.0),
            (3.0, 4.0),
            (3.0, 3.0),
            (4.0, 5.0),
            (2.0, 4.0),
            (3.0, 2.0),
            (5.0, 4.0),
            (4.0, 3.0),
        ],
        &[
            (8.0, 2.0),
            (9.0, 3.0),
            (10.0, 4.0),
            (9.0, 2.0),
            (11.0, 5.0),
            (8.0, 3.0),
            (10.0, 3.0),
            (9.0, 4.0),
        ],
    ];
    let build = |groups: &[&[(f64, f64)]]| {
        let mut x = Vec::new();
        let mut y = Vec::new();
        let mut g = Vec::new();
        for (i, group) in groups.iter().enumerate() {
            for &(a, b) in group.iter() {
                x.push(a);
                y.push(b);
                g.push(i as f64 + 1.0);
            }
        }
        dataset(
            DatasetBuilder::new()
                .numeric("x", &x)
                .numeric("y", &y)
                .numeric("g", &g),
        )
    };
    let request = comparison(BOXM).with_role("variables", &["x", "y"]);
    let result = run(&build(&groups), &request);
    let tests = table(&result, "tests");
    assert_eq!(numbers(table(&result, "groups"), "n"), [8.0, 8.0, 8.0]);
    assert_close(numbers(tests, "m")[0], 5.898526338887333, 1e-9);
    assert_close(numbers(tests, "statistic")[0], 0.8473114771819273, 1e-9);
    assert_close(numbers(tests, "statistic")[1], 5.087088853114472, 1e-9);
    assert_eq!(numbers(tests, "df1"), [6.0, 6.0]);
    assert_close(numbers(tests, "df2")[0], 10991.076923076851, 1e-9);
    assert!(numbers(tests, "df2")[1].is_nan());
    assert_close(numbers(tests, "p")[0], 0.5331341216955965, 1e-9);
    assert_close(numbers(tests, "p")[1], 0.5326929001957004, 1e-9);

    // A group with no more cases than variables leaves the test undefined.
    let small: [&[(f64, f64)]; 2] = [groups[0], &[(1.0, 2.0), (3.0, 4.0)]];
    let result = run(&build(&small), &request);
    let tests = table(&result, "tests");
    assert!(numbers(tests, "statistic").iter().all(|v| v.is_nan()));
    assert!(
        tests.notes.iter().any(|note| note
            .ends_with("a group has at most as many complete cases as it has variables.")),
        "{:?}",
        tests.notes
    );
}

/// Mahalanobis distances recomputed with an independent Python implementation; the distances of
/// complete cases always sum to p(n - 1).
#[test]
fn mahalanobis_outliers_values() {
    let rows: &[&[f64]] = &[
        &[1.0, 2.0],
        &[2.0, 3.0],
        &[3.0, 3.0],
        &[4.0, 5.0],
        &[5.0, 4.0],
        &[6.0, 7.0],
        &[2.0, 2.0],
        &[9.0, 1.0],
        &[3.0, 6.0],
        &[5.0, 5.0],
    ];
    let expected = [
        2.326750448833034,
        0.8445242369838419,
        0.32746858168761206,
        0.38779174147217244,
        0.18527827648114903,
        3.274685816876122,
        1.4800718132854576,
        7.087971274685817,
        1.5554757630161582,
        0.5299820466786356,
    ];
    let result = run(&dataset(by_rows(rows)), &several_variables(MAHA, 2));
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "n"), [10.0]);
    let outliers = table(&result, "outliers");
    assert_eq!(
        numbers(outliers, "case"),
        (1..=10).map(f64::from).collect::<Vec<_>>()
    );
    for (found, want) in numbers(outliers, "d2").iter().zip(expected) {
        assert_close(*found, want, 1e-9);
    }
    assert_close(numbers(outliers, "d2").iter().sum::<f64>(), 18.0, 1e-12);
    assert_close(numbers(outliers, "p")[7], 0.02889792061926258, 1e-9);

    // An incomplete case is missing, not screened, and keeps its number skipped.
    let mut with_gap: Vec<&[f64]> = rows.to_vec();
    with_gap.push(&[f64::NAN, 3.0]);
    let result = run(&dataset(by_rows(&with_gap)), &several_variables(MAHA, 2));
    assert_eq!(numbers(table(&result, "cases"), "n"), [10.0]);
    assert_eq!(numbers(table(&result, "cases"), "missing"), [1.0]);
    assert_eq!(numbers(table(&result, "outliers"), "case").len(), 10);

    // Three variables with one clear outlier in the last case.
    let rows3: &[&[f64]] = &[
        &[12.914636, 19.851547, 29.207819],
        &[7.766162, 18.064913, 30.270856],
        &[11.911245, 19.190782, 30.788106],
        &[7.420774, 20.096152, 29.373846],
        &[7.226004, 18.360151, 32.256388],
        &[8.508000, 20.567690, 28.212802],
        &[14.311145, 19.963535, 25.690567],
        &[8.329608, 21.218584, 31.451807],
        &[12.288772, 19.726488, 24.437315],
        &[9.986200, 20.652218, 26.589513],
        &[9.906084, 19.346744, 29.550372],
        &[8.601339, 19.046996, 27.738638],
        &[5.125492, 19.016852, 31.192677],
        &[11.407611, 19.395586, 32.037993],
        &[25.0, 5.0, 8.0],
    ];
    let result = run(&dataset(by_rows(rows3)), &several_variables(MAHA, 3));
    let outliers = table(&result, "outliers");
    assert_close(numbers(outliers, "d2").iter().sum::<f64>(), 42.0, 1e-12);
    assert_close(numbers(outliers, "d2")[14], 12.725303890544414, 1e-9);
    assert_close(numbers(outliers, "p")[14], 0.005269927522550404, 1e-9);

    // Collinear variables have a singular covariance; two cases cannot span two variables.
    let collinear: Vec<Vec<f64>> = (1..=6)
        .map(|i| vec![f64::from(i), 2.0 * f64::from(i)])
        .collect();
    assert!(mahalanobis_squared(&collinear).is_none());
    assert!(mahalanobis_squared(&[vec![1.0, 2.0], vec![3.0, 4.0]]).is_none());
}

/// Little's MCAR test: values from an independent Python EM implementation; the airquality data
/// set reproduces the printed naniar values chi2 = 35.1, df = 14, p = 0.00142, 4 patterns.
#[test]
fn little_mcar_values() {
    let nan = f64::NAN;
    let rows: &[&[f64]] = &[
        &[1.0, 2.0, 3.0],
        &[2.0, 3.0, 4.0],
        &[3.0, nan, 5.0],
        &[4.0, 5.0, nan],
        &[5.0, 6.0, 7.0],
        &[nan, 2.0, 3.0],
        &[3.0, 4.0, 4.0],
        &[4.0, nan, 6.0],
        &[6.0, 7.0, 8.0],
        &[2.0, 2.0, 2.0],
        &[5.0, 5.0, 6.0],
        &[7.0, nan, 9.0],
        &[8.0, 9.0, nan],
        &[nan, nan, 4.0],
        &[4.0, 4.0, 5.0],
        &[6.0, 6.0, 7.0],
        &[3.0, 3.0, 3.0],
        &[9.0, 10.0, 11.0],
    ];
    let result = run(&dataset(by_rows(rows)), &several_variables(LITTLE, 3));
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "n"), [18.0]);
    assert_eq!(numbers(tests, "patterns"), [5.0]);
    assert_close(numbers(tests, "chi2")[0], 7.655442006657, 1e-8);
    assert_eq!(numbers(tests, "df"), [7.0]);
    assert_close(numbers(tests, "p")[0], 0.363954465818, 1e-8);
    let owned: Vec<Vec<f64>> = rows.iter().map(|row| row.to_vec()).collect();
    let direct = little_mcar(&owned).expect("a test");
    assert_eq!(numbers(tests, "chi2")[0], direct.chi2);
    assert!(direct.converged);

    // The airquality data of R (153 cases, six variables): naniar prints 35.1, 14, 0.00142, 4.
    let columns = airquality_columns();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("ozone", &columns[0])
            .numeric("solar", &columns[1])
            .numeric("wind", &columns[2])
            .numeric("temp", &columns[3])
            .numeric("month", &columns[4])
            .numeric("day", &columns[5]),
    );
    let request = normality(LITTLE).with_role(
        "variables",
        &["ozone", "solar", "wind", "temp", "month", "day"],
    );
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "n"), [153.0]);
    assert_eq!(numbers(tests, "patterns"), [4.0]);
    assert_eq!(numbers(tests, "df"), [14.0]);
    assert_close(numbers(tests, "chi2")[0], 35.1061727190, 1e-8);
    assert_close(numbers(tests, "p")[0], 0.0014177599, 1e-6);

    // Nothing missing: no test. Patterns that never overlap: no degrees of freedom.
    let complete = dataset(by_rows(&[
        &[1.0, 2.0],
        &[3.0, 5.0],
        &[4.0, 4.0],
        &[6.0, 8.0],
    ]));
    let result = run(&complete, &several_variables(LITTLE, 2));
    let tests = table(&result, "tests");
    assert!(
        tests
            .notes
            .iter()
            .any(|note| note.ends_with("there are no missing values.")),
        "{:?}",
        tests.notes
    );
    let disjoint = dataset(by_rows(&[
        &[1.0, nan],
        &[2.0, nan],
        &[nan, 3.0],
        &[nan, 4.0],
    ]));
    let result = run(&disjoint, &several_variables(LITTLE, 2));
    let tests = table(&result, "tests");
    assert!(
        tests
            .notes
            .iter()
            .any(|note| note.ends_with("the observed patterns leave no degrees of freedom.")),
        "{:?}",
        tests.notes
    );
}
