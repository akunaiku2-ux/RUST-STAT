//! Profile defaults (B.7): the same request under Neutral, SPSS and Stata must give the
//! published-convention numbers of that package. Anchors were recomputed from the shipped
//! algorithms (AS R94 weights, Stata moment-beta, Pratt/Wilcoxon zero rules, Welch) in
//! Python with SciPy 1.17.1; see `docs/literature/profiles.md`.

use stat_contract::{Block, MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;

use crate::{assert_close, assert_printed, crosstab, dataset, numbers, run, table, texts};

const SPEARMAN_X: [f64; 12] = [2.5, 1.0, 4.2, 3.1, 5.8, 2.9, 6.4, 4.7, 3.3, 7.1, 5.2, 6.9];
const SPEARMAN_Y: [f64; 12] = [
    10.2, 9.8, 12.5, 15.1, 16.4, 14.9, 11.7, 17.2, 12.9, 18.3, 16.9, 13.6,
];

fn pair_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("first", &["x"])
        .with_role("second", &["y"])
}

/// Neutral enumerates the exact permutation p; SPSS falls back to the t approximation;
/// Stata uses its moment-beta approximation. Rho is profile-invariant.
#[test]
fn spearman_p_follows_the_profile() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &SPEARMAN_X)
            .numeric("y", &SPEARMAN_Y),
    );
    let request = pair_request("general.corr.spearman");

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "rho")[0], 0.54545455, 1e-7);
    assert_close(numbers(tests, "p")[0], 0.07080647, 1e-6);
    assert_close(numbers(tests, "p_exact")[0], 0.07080647, 1e-6);
    assert_eq!(texts(tests, "method"), ["exact permutation"]);

    let spss = run(&data, &request.clone().with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert_close(numbers(tests, "p")[0], 0.06661188, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_eq!(texts(tests, "method"), ["t approximation"]);

    let stata = run(&data, &request.with_profile(Profile::Stata));
    let tests = table(&stata, "tests");
    assert_close(numbers(tests, "p")[0], 0.06772490, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_eq!(texts(tests, "method"), ["Stata moment-beta approximation"]);
}

/// Kendall tau-b on tied data: the exact distribution is unavailable, so the headline
/// is the normal approximation — without continuity correction except under Stata,
/// whose `ktau` formula shrinks |S| by one.
#[test]
fn kendall_continuity_follows_the_profile() {
    let knobs = [3.1, 2.9, 3.3, 3.1, 2.5, 4.2, 3.1, 5.8, 2.9, 4.7, 3.3, 6.4];
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &knobs)
            .numeric("y", &SPEARMAN_Y),
    );
    let request = pair_request("general.corr.kendall_tau_b");

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "tau_b")[0], 0.33096526, 1e-7);
    assert_close(numbers(tests, "z")[0], 1.45960090, 1e-7);
    assert_close(numbers(tests, "p")[0], 0.14439979, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_eq!(texts(tests, "method"), ["normal approximation"]);

    let spss = run(&data, &request.clone().with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert_close(numbers(tests, "z")[0], 1.45960090, 1e-7);

    let stata = run(&data, &request.with_profile(Profile::Stata));
    let tests = table(&stata, "tests");
    assert_close(numbers(tests, "z")[0], 1.39009609, 1e-7);
    assert_close(numbers(tests, "p")[0], 0.16449970, 1e-6);
    assert_eq!(
        texts(tests, "method"),
        ["normal approximation (continuity correction)"]
    );
}

/// Tied values: Neutral/SPSS score the ranks 1..n (AS R94, ties ignored); Stata averages
/// the ranks of equal values (its `swilk` convention), which moves W and p.
#[test]
fn shapiro_wilk_ties_follow_the_profile() {
    let knobs = [3.1, 2.9, 3.3, 3.1, 2.5, 4.2, 3.1, 5.8, 2.9, 4.7, 3.3, 6.4];
    let data = dataset(DatasetBuilder::new().numeric("x", &knobs));
    let request = MethodRequest::new("general.assumptions.shapiro_wilk", "ds-1")
        .with_role("variables", &["x"]);

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "w")[0], 0.81431657, 1e-7);
    assert_close(numbers(tests, "p")[0], 0.01369242, 1e-6);

    let spss = run(&data, &request.clone().with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert_close(numbers(tests, "w")[0], 0.81431657, 1e-7);

    let stata = run(&data, &request.with_profile(Profile::Stata));
    let tests = table(&stata, "tests");
    assert_close(numbers(tests, "w")[0], 0.82100761, 1e-7);
    assert_close(numbers(tests, "p")[0], 0.01640175, 1e-6);
}

/// Zero differences: Neutral keeps them in the ranking (Pratt) with an exact p; SPSS drops
/// them (Wilcoxon) and reports only the asymptotic p. Stata matches Neutral here.
#[test]
fn wilcoxon_zero_handling_follows_the_profile() {
    let diffs = [
        1.5, -0.5, 0.0, 2.5, 0.0, -1.0, 3.0, 0.5, -2.0, 1.0, 0.0, 4.0,
    ];
    let without = [10.0; 12];
    let with: Vec<f64> = without
        .iter()
        .zip(diffs)
        .map(|(base, d)| base + d)
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("without", &without)
            .numeric("with", &with),
    );
    let request = pair_request("general.nonpar.wilcoxon")
        .with_role("first", &["without"])
        .with_role("second", &["with"]);

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "variance")[0], 158.75, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.20412693, 1e-6);
    assert_close(numbers(tests, "p_exact")[0], 0.2265625, 1e-12);

    let stata = run(&data, &request.clone().with_profile(Profile::Stata));
    assert_close(
        numbers(table(&stata, "tests"), "variance")[0],
        158.75,
        1e-12,
    );

    let spss = run(&data, &request.with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert_close(numbers(tests, "variance")[0], 71.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.17231626, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
}

/// Mann-Whitney: Neutral enumerates the exact p; SPSS reports the asymptotic p only.
#[test]
fn mann_whitney_exact_p_follows_the_profile() {
    let values = [1.0, 2.0, 4.0, 7.0, 3.0, 5.0, 6.0, 8.0, 9.0];
    let groups = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &values)
            .numeric("g", &groups),
    );
    let request = MethodRequest::new("general.nonpar.mann_whitney", "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_close(numbers(tests, "p_exact")[0], 24.0 / 126.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.14164469, 1e-6);

    let spss = run(&data, &request.with_profile(Profile::Spss));
    let tests = table(&spss, "tests");
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_close(numbers(tests, "p")[0], 0.14164469, 1e-6);
}

/// One-way ANOVA: Neutral headlines the Welch test; SPSS and Stata headline the
/// classic F test only (no Welch block), and SPSS uses adjusted effect limits.
#[test]
fn oneway_welch_follows_the_profile() {
    let plants: [[f64; 10]; 3] = [
        [4.17, 5.58, 5.18, 6.11, 4.50, 4.61, 5.17, 4.53, 5.33, 5.14],
        [4.81, 4.17, 4.41, 3.59, 5.87, 3.83, 6.03, 4.89, 4.32, 4.69],
        [6.31, 5.12, 5.54, 5.50, 5.37, 5.29, 4.92, 6.15, 5.80, 5.26],
    ];
    let (mut values, mut groups) = (Vec::new(), Vec::new());
    for (code, group) in plants.iter().enumerate() {
        values.extend(group);
        groups.extend(std::iter::repeat_n(code as f64, group.len()));
    }
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &values)
            .numeric("g", &groups),
    );
    let request = MethodRequest::new("general.anova.oneway", "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);

    let neutral = run(&data, &request);
    assert_printed(numbers(table(&neutral, "welch"), "f")[0], "5.181");
    assert_printed(numbers(table(&neutral, "anova"), "f")[0], "4.846");

    let stata = run(&data, &request.clone().with_profile(Profile::Stata));
    assert_printed(numbers(table(&stata, "anova"), "f")[0], "4.846");

    let spss = run(&data, &request.with_profile(Profile::Spss));
    let ids: Vec<&str> = spss
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Table(table) => Some(table.id.as_str()),
            _ => None,
        })
        .collect();
    assert!(!ids.contains(&"welch"), "{ids:?}");
    let stata_ids: Vec<&str> = stata
        .blocks
        .iter()
        .filter_map(|block| match block {
            Block::Table(table) => Some(table.id.as_str()),
            _ => None,
        })
        .collect();
    assert!(!stata_ids.contains(&"welch"), "{stata_ids:?}");
    assert_printed(numbers(table(&spss, "anova"), "f")[0], "4.846");
    assert_printed(numbers(table(&spss, "anova"), "p")[0], "0.0159");
}

/// Independent t-test: Neutral headlines Welch with the average-variance standardizer;
/// SPSS headlines both tests with the pooled standardizer; Stata headlines the pooled
/// test. The standardizer changes Cohen's d in the third decimal.
#[test]
fn ttest_variances_and_standardizer_follow_the_profile() {
    let values = [2.0, 4.0, 5.0, 9.0, 1.0, 3.0, 3.0, 6.0, 8.0];
    let groups = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0, 1.0];
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x", &values)
            .numeric("g", &groups),
    );
    let request = MethodRequest::new("general.ttest.independent", "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"]);
    let has = |result: &crate::MethodResult, target: f64| {
        numbers(table(result, "effects"), "estimate")
            .iter()
            .any(|value| (value - target).abs() <= 1e-6 * target.abs())
    };

    let neutral = run(&data, &request);
    let tests = table(&neutral, "tests");
    assert_eq!(texts(tests, "variances"), ["Unequal (Welch)"]);
    assert_close(numbers(tests, "df")[0], 6.367560, 1e-6);
    assert!(
        has(&neutral, 0.27965647),
        "average standardizer: {:?}",
        numbers(table(&neutral, "effects"), "estimate")
    );

    let spss = run(&data, &request.clone().with_profile(Profile::Spss));
    assert_eq!(
        texts(table(&spss, "tests"), "variances"),
        ["Unequal (Welch)", "Equal (Student)"]
    );
    assert!(
        has(&spss, 0.28084380),
        "pooled standardizer: {:?}",
        numbers(table(&spss, "effects"), "estimate")
    );

    let stata = run(&data, &request.with_profile(Profile::Stata));
    let tests = table(&stata, "tests");
    assert_eq!(texts(tests, "variances"), ["Equal (Student)"]);
    assert_close(numbers(tests, "df")[0], 7.0, 1e-12);
    assert!(
        has(&stata, 0.28084380),
        "pooled standardizer: {:?}",
        numbers(table(&stata, "effects"), "estimate")
    );
}

/// Descriptives: percentiles use type 8 (Neutral), type 6 (SPSS, Weibull) and type 2
/// (Stata, averaged); skewness/kurtosis are bias-adjusted except under Stata, which
/// reports the moment ratios.
#[test]
fn summary_quantiles_and_shape_follow_the_profile() {
    let values: Vec<f64> = (1..=74).map(f64::from).collect();
    let data = dataset(DatasetBuilder::new().numeric("x", &values));
    let request =
        MethodRequest::new("general.descriptives.summary", "ds-1").with_role("variables", &["x"]);

    for (profile, p25, p75) in [
        (Profile::Neutral, 18.9166667, 56.0833333),
        (Profile::Spss, 18.75, 56.25),
        (Profile::Stata, 19.0, 56.0),
    ] {
        let result = run(&data, &request.clone().with_profile(profile));
        let percentiles = table(&result, "percentiles");
        assert_close(numbers(percentiles, "p25")[0], p25, 1e-7);
        assert_close(numbers(percentiles, "p75")[0], p75, 1e-7);
    }

    let skewed = [1.0, 1.0, 2.0, 3.0, 4.0, 5.0, 9.0, 20.0];
    let data = dataset(DatasetBuilder::new().numeric("x", &skewed));
    let neutral = run(&data, &request);
    let shape = table(&neutral, "shape");
    assert_close(numbers(shape, "skewness")[0], 2.02148913, 1e-7);
    assert_close(numbers(shape, "kurtosis")[0], 4.26718692, 1e-7);

    let stata = run(&data, &request.with_profile(Profile::Stata));
    let shape = table(&stata, "shape");
    assert_close(numbers(shape, "skewness")[0], 1.62079709, 1e-7);
    // The moment kurtosis is b2 (normal = 3), not the excess form.
    assert_close(numbers(shape, "kurtosis")[0], 4.36532711, 1e-7);
}

/// Explore: Neutral counts each variable over its own valid cases (pairwise); SPSS
/// counts only complete cases (listwise), so both n shrink to the overlap.
#[test]
fn explore_missing_handling_follows_the_profile() {
    let a = [1.0, 2.0, 3.0, f64::NAN, 5.0, 6.0, 7.0, 8.0];
    let b = [2.0, 4.0, f64::NAN, 8.0, 10.0, 12.0, 14.0, 16.0];
    let data = dataset(DatasetBuilder::new().numeric("a", &a).numeric("b", &b));
    let request = MethodRequest::new("general.descriptives.explore", "ds-1")
        .with_role("variables", &["a", "b"]);

    let neutral = run(&data, &request);
    assert_eq!(numbers(table(&neutral, "summary"), "n"), [7.0, 7.0]);

    let spss = run(&data, &request.with_profile(Profile::Spss));
    assert_eq!(numbers(table(&spss, "summary"), "n"), [6.0, 6.0]);
}

/// Crosstabs association: Neutral prints row percentages by default; SPSS and Stata
/// print none. The test statistics do not depend on the profile.
#[test]
fn association_percentages_follow_the_profile() {
    let data = dataset(crosstab(&[&[12.0, 4.0], &[6.0, 10.0]]));
    let request = MethodRequest::new("general.crosstabs.association", "ds-1")
        .with_role("row", &["row"])
        .with_role("column", &["column"]);
    let percentage_blocks = |result: &crate::MethodResult| {
        result
            .blocks
            .iter()
            .filter_map(|block| match block {
                Block::Table(table) if table.id.contains("percentages") => Some(table.id.as_str()),
                _ => None,
            })
            .count()
    };

    let neutral = run(&data, &request);
    assert_eq!(percentage_blocks(&neutral), 1);
    let statistics = numbers(table(&neutral, "tests"), "statistic");

    for profile in [Profile::Spss, Profile::Stata] {
        let result = run(&data, &request.clone().with_profile(profile));
        assert_eq!(percentage_blocks(&result), 0, "{profile:?}");
        let other = numbers(table(&result, "tests"), "statistic");
        assert!(
            other
                .iter()
                .zip(&statistics)
                .all(|(a, b)| a == b || (a.is_nan() && b.is_nan()))
        );
    }
}

/// Risk/odds ratios: the interval methods and the compared categories follow the
/// profile — Neutral/Newcombe/Koopman/Baptista-Pike mid-p on the last categories,
/// SPSS/Woolf/Katz on the first, Stata/exact/Wald.
#[test]
fn risk_intervals_follow_the_profile() {
    let data = dataset(crosstab(&[&[2.0, 12.0], &[9.0, 7.0]]));
    let request = MethodRequest::new("general.crosstabs.risk_odds_ratio", "ds-1")
        .with_role("group", &["row"])
        .with_role("outcome", &["column"]);

    let neutral = run(&data, &request);
    let effects = table(&neutral, "effects");
    assert_eq!(
        texts(effects, "interval"),
        ["Newcombe", "Koopman (score)", "Baptista-Pike, mid-p"]
    );
    assert_close(numbers(effects, "estimate")[1], 0.51041667, 1e-7);

    let spss = run(&data, &request.clone().with_profile(Profile::Spss));
    let effects = table(&spss, "effects");
    assert_eq!(
        texts(effects, "interval"),
        ["Newcombe", "Katz (log)", "Woolf (logit)"]
    );
    assert_close(
        numbers(effects, "estimate")[1],
        (2.0 / 14.0) / (9.0 / 16.0),
        1e-12,
    );

    let stata = run(&data, &request.with_profile(Profile::Stata));
    assert_eq!(
        texts(table(&stata, "effects"), "interval"),
        ["Wald", "Katz (log)", "Conditional, exact"]
    );
}

/// Proportion intervals: Neutral headlines Wilson, Stata the exact Clopper-Pearson,
/// SPSS prints all five intervals.
#[test]
fn proportion_intervals_follow_the_profile() {
    let foreign: Vec<Option<bool>> = (0..74).map(|car| Some(car < 22)).collect();
    let data = dataset(DatasetBuilder::new().boolean("foreign", &foreign));
    let request = MethodRequest::new(
        "general.descriptives.proportion_confidence_intervals",
        "ds-1",
    )
    .with_role("variables", &["foreign"]);

    let stata = run(&data, &request.clone().with_profile(Profile::Stata));
    assert_eq!(
        texts(table(&stata, "proportions"), "interval"),
        ["Clopper-Pearson (exact)"]
    );

    let spss = run(&data, &request.with_profile(Profile::Spss));
    assert_eq!(
        texts(table(&spss, "proportions"), "interval"),
        [
            "Wilson",
            "Jeffreys",
            "Agresti-Coull",
            "Clopper-Pearson (exact)",
            "Wald"
        ]
    );
}
