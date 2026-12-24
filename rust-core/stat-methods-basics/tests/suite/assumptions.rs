use proptest::prelude::*;
use stat_contract::{ChartKind, MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::lilliefors::{abdi_molin, approximate_p, dallal_wilkinson, distance};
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
    #![proptest_config(ProptestConfig { cases: 20_000, max_global_rejects: 100_000, ..ProptestConfig::default() })]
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
