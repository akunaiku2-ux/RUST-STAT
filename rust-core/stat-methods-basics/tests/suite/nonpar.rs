use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_math::distribution::{Continuous, Normal};
use stat_methods_basics::nonpar::{
    ZeroRule, jonckheere, jonckheere_p, kolmogorov_sf, ks_one_sample, ks_two_sample, mann_whitney,
    mood_median, runs_test, sign_interval, sign_test, wilcoxon,
};
use stat_methods_basics::ttest::means::Alternative;

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table};

const MANN_WHITNEY: &str = "general.nonpar.mann_whitney";
const WILCOXON: &str = "general.nonpar.wilcoxon";
const KRUSKAL: &str = "general.nonpar.kruskal_wallis";
const FRIEDMAN: &str = "general.nonpar.friedman";
const GOF: &str = "general.nonpar.chi_square_goodness_of_fit";
const SIGN: &str = "general.nonpar.sign_test";
const MOOD: &str = "general.nonpar.mood_median";
const JONCKHEERE: &str = "general.nonpar.jonckheere_terpstra";
const RUNS: &str = "general.nonpar.runs_test";
const KS_TWO: &str = "general.nonpar.ks_two_sample";
const KS_ONE: &str = "general.nonpar.ks_one_sample";

/// NIST e-Handbook 7.3.5: coded particle counts of two wafer-cleaning systems.
const WAFER_A: [f64; 11] = [
    0.55, 0.67, 0.43, 0.51, 0.48, 0.60, 0.71, 0.53, 0.44, 0.65, 0.75,
];
const WAFER_B: [f64; 11] = [
    0.49, 0.68, 0.59, 0.72, 0.67, 0.77, 0.65, 0.48, 0.62, 0.75, 0.59,
];

/// Stata manual `[R] signrank`: fuel additive, one car measured with and without treatment.
const FUEL_WITHOUT: [f64; 12] = [
    20.0, 23.0, 21.0, 25.0, 18.0, 17.0, 18.0, 24.0, 20.0, 24.0, 24.0, 19.0,
];
const FUEL_WITH: [f64; 12] = [
    24.0, 25.0, 21.0, 22.0, 23.0, 18.0, 16.0, 28.0, 24.0, 27.0, 23.0, 23.0,
];

/// Hollander & Wolfe (1973) rounding times, as printed in the R `friedman.test` manual.
const ROUNDING: [[f64; 3]; 22] = [
    [5.40, 5.50, 5.55],
    [5.85, 5.70, 5.75],
    [5.20, 5.60, 5.50],
    [5.55, 5.50, 5.40],
    [5.90, 5.85, 5.70],
    [5.45, 5.55, 5.60],
    [5.40, 5.40, 5.35],
    [5.45, 5.50, 5.35],
    [5.25, 5.15, 5.00],
    [5.85, 5.80, 5.70],
    [5.25, 5.20, 5.10],
    [5.65, 5.55, 5.45],
    [5.60, 5.35, 5.45],
    [5.05, 5.00, 4.95],
    [5.50, 5.50, 5.40],
    [5.45, 5.55, 5.50],
    [5.55, 5.55, 5.35],
    [5.45, 5.50, 5.55],
    [5.50, 5.45, 5.25],
    [5.65, 5.60, 5.40],
    [5.70, 5.65, 5.55],
    [6.30, 6.30, 6.25],
];

fn grouped_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
}

fn grouped(groups: &[&[f64]]) -> DatasetBuilder {
    let mut values = Vec::new();
    let mut codes = Vec::new();
    for (code, group) in groups.iter().enumerate() {
        values.extend(group.iter().copied());
        codes.extend(vec![code as f64; group.len()]);
    }
    DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("g", &codes)
}

fn paired_request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("first", &["without"])
        .with_role("second", &["with"])
}

fn fuel() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("without", &FUEL_WITHOUT)
            .numeric("with", &FUEL_WITH),
    )
}

/// NIST 7.3.5 prints rank sums 106/147, U = 40 (smaller) and the uncorrected z = -1.346. The
/// tie-corrected variance (five tied pairs) gives z = -1.348037; the exact p-value over the
/// C(22,11) assignments of the observed ranks is 131628/705432.
#[test]
fn nist_mann_whitney() {
    let result = run(
        &dataset(grouped(&[&WAFER_A, &WAFER_B])),
        &grouped_request(MANN_WHITNEY),
    );
    let ranks = table(&result, "ranks");
    assert_eq!(numbers(ranks, "rank_sum"), [106.0, 147.0]);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "u")[0], 40.0, 1e-12);
    assert_close(numbers(tests, "expected")[0], 60.5, 1e-12);
    assert_close(numbers(tests, "variance")[0], 231.2619047619, 1e-9);
    assert_close(numbers(tests, "z")[0], -1.348037, 1e-6);
    assert_close(numbers(tests, "p")[0], 0.1776464832, 1e-6);
    assert_close(numbers(tests, "p_exact")[0], 131628.0 / 705432.0, 1e-6);
    assert_close(numbers(tests, "superiority")[0], 40.0 / 121.0, 1e-9);
    assert_close(numbers(tests, "hl")[0], -0.06, 1e-9);
    assert_close(numbers(tests, "ci_lower")[0], -0.16, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.03, 1e-9);
}

/// The SPSS profile runs the asymptotic test by default (exact p-values need the add-on); here
/// the normal-approximation interval has the same endpoints as the exact one.
#[test]
fn mann_whitney_spss_profile() {
    let request = grouped_request(MANN_WHITNEY).with_profile(Profile::Spss);
    let result = run(&dataset(grouped(&[&WAFER_A, &WAFER_B])), &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "p")[0], 0.1776464832, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_close(numbers(tests, "ci_lower")[0], -0.16, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.03, 1e-9);
}

/// The continuity correction moves z toward zero and widens the normal interval by one step.
#[test]
fn mann_whitney_continuity_correction() {
    let request = grouped_request(MANN_WHITNEY)
        .with_option("continuity_correction", true)
        .with_option("exact_p", false);
    let result = run(&dataset(grouped(&[&WAFER_A, &WAFER_B])), &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "z")[0], -1.315158, 1e-6);
    assert_close(numbers(tests, "p")[0], 0.1884567916, 1e-6);
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert_close(numbers(tests, "ci_lower")[0], -0.17, 1e-9);
    assert_close(numbers(tests, "ci_upper")[0], 0.03, 1e-9);
}

#[test]
fn mann_whitney_all_tied() {
    let data = dataset(grouped(&[&[5.0, 5.0, 5.0], &[5.0, 5.0, 5.0]]));
    let result = run(&data, &grouped_request(MANN_WHITNEY));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "u")[0], 4.5, 1e-12);
    assert_close(numbers(tests, "superiority")[0], 0.5, 1e-12);
    assert_close(numbers(tests, "hl")[0], 0.0, 1e-12);
    assert!(numbers(tests, "z")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
    assert!(numbers(tests, "p_exact")[0].is_nan());
    assert!(numbers(tests, "ci_lower")[0].is_nan());
}

#[test]
fn mann_whitney_weighted_refused() {
    let builder = grouped(&[&WAFER_A[..3], &WAFER_B[..3]])
        .numeric("w", &[2.0, 1.0, 1.0, 1.0, 1.0, 1.0])
        .weight("w");
    let result = run(&dataset(builder), &grouped_request(MANN_WHITNEY));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "u")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
}

#[test]
fn mann_whitney_three_groups_rejected() {
    let data = dataset(grouped(&[&[1.0], &[2.0], &[3.0]]));
    assert_eq!(
        issues(&data, &grouped_request(MANN_WHITNEY)),
        ["E_INVALID_REQUEST"]
    );
}

/// Stata `[R] signrank` fuel example under Pratt's rule: sums 13.5/63.5, unadjusted variance
/// 162.50, tie adjustment -1.62, zero adjustment -0.25, adjusted 160.62; z = -1.973,
/// p = 0.0485, exact p = 0.0479 (98 of 2048 sign assignments).
#[test]
fn stata_wilcoxon_pratt() {
    let result = run(&fuel(), &paired_request(WILCOXON));
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "n"), [12.0]);
    let signed = table(&result, "signed_ranks");
    assert_eq!(numbers(signed, "n"), [3.0, 8.0, 1.0]);
    assert_eq!(numbers(signed, "sum_of_ranks"), [13.5, 63.5, 1.0]);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "t_plus")[0], 13.5, 1e-12);
    assert_close(numbers(tests, "expected")[0], 38.5, 1e-12);
    assert_close(numbers(tests, "variance")[0], 160.625, 1e-9);
    assert_printed(numbers(tests, "z")[0], "-1.973");
    assert_printed(numbers(tests, "p")[0], "0.0485");
    assert_printed(numbers(tests, "p_exact")[0], "0.0479");
    assert_close(numbers(tests, "hl")[0], -2.0, 1e-12);
    assert_close(numbers(tests, "ci_lower")[0], -4.5, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], -0.5, 1e-12);
}

/// Dropping the zero before ranking gives z = -2.0135 and p = 0.0441 on the same data; the
/// exact two-sided p-value is 96/2048 by enumeration over the sign assignments.
#[test]
fn wilcoxon_zero_rule() {
    let request = paired_request(WILCOXON).with_option("zero_method", "wilcoxon");
    let result = run(&fuel(), &request);
    let signed = table(&result, "signed_ranks");
    assert_eq!(numbers(signed, "n"), [3.0, 8.0, 1.0]);
    assert!(numbers(signed, "sum_of_ranks")[2].is_nan());
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "t_plus")[0], 10.5, 1e-12);
    assert_close(numbers(tests, "expected")[0], 33.0, 1e-12);
    assert_close(numbers(tests, "variance")[0], 124.875, 1e-9);
    assert_printed(numbers(tests, "z")[0], "-2.013");
    assert_printed(numbers(tests, "p")[0], "0.0441");
    assert_close(numbers(tests, "p_exact")[0], 96.0 / 2048.0, 1e-9);
    assert_close(numbers(tests, "ci_lower")[0], -3.5, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], -0.5, 1e-12);
}

/// SPSS legacy dialogs drop the zero and report only the asymptotic p-value by default.
#[test]
fn wilcoxon_spss_profile() {
    let request = paired_request(WILCOXON).with_profile(Profile::Spss);
    let result = run(&fuel(), &request);
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "p")[0], "0.0441");
    assert!(numbers(tests, "p_exact")[0].is_nan());
}

#[test]
fn wilcoxon_all_zero_differences() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("without", &[3.0, 1.0, 4.0])
            .numeric("with", &[3.0, 1.0, 4.0]),
    );
    let result = run(&data, &paired_request(WILCOXON));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "z")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
    assert!(numbers(tests, "hl")[0].is_nan());
}

/// NIST 7.4.1 prints H = 13.678 without the tie correction; the one tied pair (2.4) gives the
/// corrected H = 13.690430 on chi-square 3 df.
#[test]
fn nist_kruskal_wallis() {
    let groups: Vec<&[f64]> = vec![
        &[4.2, 4.6, 3.9, 4.0],
        &[3.3, 2.4, 2.6, 3.8, 2.8],
        &[1.9, 2.4, 2.1, 2.7, 1.8],
        &[3.5, 3.1, 3.7, 4.1, 4.4],
    ];
    let result = run(&dataset(grouped(&groups)), &grouped_request(KRUSKAL));
    let ranks = table(&result, "ranks");
    assert_eq!(numbers(ranks, "rank_sum"), [65.0, 41.5, 17.5, 66.0]);
    let tests = table(&result, "tests");
    assert_printed(numbers(tests, "h")[0], "13.690");
    assert_close(numbers(tests, "h")[0], 13.6904302019, 1e-6);
    assert_close(numbers(tests, "df")[0], 3.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.0033582974, 1e-5);
    assert_close(numbers(tests, "epsilon_squared")[0], 0.760579, 1e-6);
}

#[test]
fn kruskal_wallis_all_tied() {
    let data = dataset(grouped(&[&[2.0, 2.0], &[2.0, 2.0], &[2.0, 2.0]]));
    let result = run(&data, &grouped_request(KRUSKAL));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "h")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
}

fn friedman_request() -> MethodRequest {
    MethodRequest::new(FRIEDMAN, "ds-1")
        .with_role("variables", &["y"])
        .with_role("group", &["treat"])
        .with_role("block", &["block"])
}

fn friedman_data(rows: &[[f64; 3]]) -> stat_data::Dataset {
    let (mut y, mut treat, mut block) = (Vec::new(), Vec::new(), Vec::new());
    for (b, row) in rows.iter().enumerate() {
        for (t, value) in row.iter().enumerate() {
            y.push(*value);
            treat.push((t + 1) as f64);
            block.push((b + 1) as f64);
        }
    }
    dataset(
        DatasetBuilder::new()
            .numeric("y", &y)
            .numeric("treat", &treat)
            .numeric("block", &block),
    )
}

/// Values computed from the printed Hollander & Wolfe matrix (the R manual prints no numbers):
/// rank sums 53/47/32, tie correction 0.954545, Q = 11.142857, F = 7.121739 on (2, 42),
/// W = 0.253247, exact p = 0.003150 over the within-block permutations.
#[test]
fn hollander_wolfe_friedman() {
    let result = run(&friedman_data(&ROUNDING), &friedman_request());
    let cases = table(&result, "cases");
    assert_eq!(numbers(cases, "blocks"), [22.0]);
    assert_eq!(numbers(cases, "dropped"), [0.0]);
    let ranks = table(&result, "ranks");
    assert_eq!(numbers(ranks, "rank_sum"), [53.0, 47.0, 32.0]);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "q")[0], 11.142857142857, 1e-9);
    assert_close(numbers(tests, "df")[0], 2.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.0038050408, 1e-6);
    assert_close(numbers(tests, "f")[0], 7.1217391304, 1e-9);
    assert_close(numbers(tests, "f_df1")[0], 2.0, 1e-12);
    assert_close(numbers(tests, "f_df2")[0], 42.0, 1e-12);
    assert_close(numbers(tests, "p_f")[0], 0.0021712984, 1e-6);
    assert_close(numbers(tests, "w")[0], 0.2532467532, 1e-9);
    assert_close(numbers(tests, "p_exact")[0], 0.003149827282, 1e-5);
}

/// Perfect agreement in two blocks: Q reaches its maximum n(k-1), F is infinite, and the exact
/// p-value is 6 of the 36 equally likely assignment pairs.
#[test]
fn friedman_perfect_agreement() {
    let result = run(
        &friedman_data(&[[1.0, 2.0, 3.0], [1.0, 2.0, 3.0]]),
        &friedman_request(),
    );
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "q")[0], 4.0, 1e-12);
    assert_close(numbers(tests, "w")[0], 1.0, 1e-12);
    assert!(numbers(tests, "f")[0].is_nan());
    assert!(numbers(tests, "p_f")[0].is_nan());
    assert_close(numbers(tests, "p_exact")[0], 1.0 / 6.0, 1e-9);
}

fn gof_request() -> MethodRequest {
    MethodRequest::new(GOF, "ds-1").with_role("variables", &["cat"])
}

fn gof_data(counts: &[f64]) -> stat_data::Dataset {
    let codes: Vec<f64> = (1..=counts.len()).map(|i| i as f64).collect();
    dataset(
        DatasetBuilder::new()
            .numeric("cat", &codes)
            .numeric("n", counts)
            .weight("n"),
    )
}

/// R `chisq.test` counts 89 37 30 28 2 with probabilities .40 .20 .20 .19 .01; the manual prints
/// the last expected count (1.86). X2 = 5.794709 on 4 df.
#[test]
fn r_chisquare_goodness_of_fit() {
    let request = gof_request().with_option("probabilities", "0.40,0.20,0.20,0.19,0.01");
    let result = run(&gof_data(&[89.0, 37.0, 30.0, 28.0, 2.0]), &request);
    let categories = table(&result, "categories");
    let expected = numbers(categories, "expected");
    for (actual, want) in expected.iter().zip([74.4, 37.2, 37.2, 35.34, 1.86]) {
        assert_close(*actual, want, 1e-9);
    }
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "statistic")[0], 5.7947085456, 1e-9);
    assert_close(numbers(tests, "df")[0], 4.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.2150130959, 1e-6);
}

/// Probabilities that sum to 100 rescale to the proportions of the R example when asked.
#[test]
fn chisquare_rescale_probabilities() {
    let request = gof_request()
        .with_option("probabilities", "40,20,20,15,5")
        .with_option("rescale_probabilities", true);
    let result = run(&gof_data(&[89.0, 37.0, 30.0, 28.0, 2.0]), &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "statistic")[0], 9.9901433692, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.0405940433, 1e-6);
}

/// One estimated parameter spends one degree of freedom: df = 3 for the churn counts.
#[test]
fn chisquare_estimated_parameters() {
    let request = gof_request()
        .with_option("probabilities", "0.40,0.20,0.20,0.19,0.01")
        .with_option("estimated_parameters", 1);
    let result = run(&gof_data(&[89.0, 37.0, 30.0, 28.0, 2.0]), &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "df")[0], 3.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.1220366601, 1e-6);
}

/// SciPy manual example: uniform probabilities give statistic 2.0 and p = 0.849145036.
#[test]
fn chisquare_uniform() {
    let result = run(
        &gof_data(&[16.0, 18.0, 16.0, 14.0, 12.0, 12.0]),
        &gof_request(),
    );
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "statistic")[0], 2.0, 1e-9);
    assert_printed(numbers(tests, "p")[0], "0.849145");
}

/// Probabilities that do not sum to one are a request error unless rescaling is on.
#[test]
fn chisquare_probabilities_must_sum_to_one() {
    let data = gof_data(&[89.0, 37.0, 30.0, 28.0, 2.0]);
    let request = gof_request().with_option("probabilities", "40,20,20,15,5");
    assert_eq!(issues(&data, &request), ["E_INVALID_REQUEST"]);
    let request = gof_request().with_option("probabilities", "0.5,0.5");
    assert_eq!(issues(&data, &request), ["E_INVALID_REQUEST"]);
}

fn small_groups() -> impl Strategy<Value = (Vec<f64>, Vec<f64>)> {
    (
        prop::collection::vec(0_i64..=3, 1..=6),
        prop::collection::vec(0_i64..=3, 1..=6),
    )
        .prop_map(|(a, b)| {
            (
                a.into_iter().map(|v| v as f64).collect(),
                b.into_iter().map(|v| v as f64).collect(),
            )
        })
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 32, ..ProptestConfig::default() })]

    /// Swapping the groups complements U and flips z; a positive linear rescaling of both
    /// groups leaves z unchanged.
    #[test]
    fn mann_whitney_duality((x, y) in small_groups()) {
        let total = (x.len() * y.len()) as f64;
        let first = mann_whitney(&x, &y, false);
        let swapped = mann_whitney(&y, &x, false);
        prop_assert!((first.u + swapped.u - total).abs() <= 1e-9 * (1.0 + total));
        if first.variance > 0.0 {
            prop_assert!((first.z + swapped.z).abs() <= 1e-9 * (1.0 + first.z.abs()));
            let moved_x: Vec<f64> = x.iter().map(|v| 3.0 * v + 7.0).collect();
            let moved_y: Vec<f64> = y.iter().map(|v| 3.0 * v + 7.0).collect();
            let moved = mann_whitney(&moved_x, &moved_y, false);
            prop_assert!((moved.z - first.z).abs() <= 1e-9 * (1.0 + first.z.abs()));
        } else {
            prop_assert!(!first.z.is_finite());
        }
    }

    /// Without zero differences the Pratt and Wilcoxon rules are the same test.
    #[test]
    fn wilcoxon_rules_agree_without_zeros(
        diffs in prop::collection::vec((-3_i64..=-1).prop_union(1_i64..=3), 1..=9)
            .prop_map(|v| v.into_iter().map(|v| v as f64).collect::<Vec<f64>>())
    ) {
        let pratt = wilcoxon(&diffs, ZeroRule::Pratt, false);
        let plain = wilcoxon(&diffs, ZeroRule::Wilcoxon, false);
        prop_assert!((pratt.positive - plain.positive).abs() <= 1e-9);
        prop_assert!((pratt.variance - plain.variance).abs() <= 1e-9 * (1.0 + plain.variance));
        prop_assert!((pratt.z - plain.z).abs() <= 1e-9 * (1.0 + plain.z.abs()));
    }
}

// ---------------------------------------------------------------------------
// P2 additions (C-209). Literals from `docs/literature/nonpar.md` (P2 section).

const SIGN_DIFFS: [f64; 10] = [3.0, -1.0, 2.0, 5.0, -2.0, 7.0, 1.0, 4.0, 0.0, 6.0];

#[test]
fn sign_test_anchor() {
    let core = sign_test(&SIGN_DIFFS, Alternative::TwoSided);
    assert_eq!((core.positive, core.negative, core.zero), (7, 2, 1));
    assert_close(core.p, 0.1796875, 1e-9);
    assert_close(
        sign_test(&SIGN_DIFFS, Alternative::Greater).p,
        0.08984375,
        1e-9,
    );
    assert_eq!(sign_interval(&SIGN_DIFFS, 0.05), (-1.0, 6.0));

    // One-sample mode: the variable against the default hypothesised value 0.
    let data = dataset(DatasetBuilder::new().numeric("x", &SIGN_DIFFS));
    let request = MethodRequest::new(SIGN, "ds-1").with_role("first", &["x"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "positive"), [7.0]);
    assert_eq!(numbers(tests, "negative"), [2.0]);
    assert_eq!(numbers(tests, "zero"), [1.0]);
    assert_close(numbers(tests, "median")[0], 2.5, 1e-12);
    assert_close(numbers(tests, "ci_lower")[0], -1.0, 1e-12);
    assert_close(numbers(tests, "ci_upper")[0], 6.0, 1e-12);
    assert_close(numbers(tests, "p")[0], 0.1796875, 1e-9);

    // Paired mode: first minus second reproduces the same differences.
    let first: Vec<f64> = SIGN_DIFFS.iter().map(|d| 10.0 + d).collect();
    let second = vec![10.0; 10];
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &first)
            .numeric("b", &second),
    );
    let request = MethodRequest::new(SIGN, "ds-1")
        .with_role("first", &["a"])
        .with_role("second", &["b"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "p")[0], 0.1796875, 1e-9);
}

#[test]
fn sign_test_all_zero() {
    let data = dataset(DatasetBuilder::new().numeric("x", &[0.0, 0.0, 0.0]));
    let request = MethodRequest::new(SIGN, "ds-1").with_role("first", &["x"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "zero"), [3.0]);
    assert!(numbers(tests, "p")[0].is_nan());
}

#[test]
fn mood_median_anchors() {
    let two: [&[f64]; 2] = [
        &[1.0, 3.0, 4.0, 6.0, 9.0, 12.0],
        &[2.0, 5.0, 7.0, 8.0, 10.0, 15.0, 20.0],
    ];
    let core = mood_median(&two);
    assert_eq!(core.above, [2, 4]);
    assert_eq!(core.below, [4, 3]);
    assert_close(core.grand_median, 7.0, 1e-12);
    assert_close(core.chi2, 0.7369614512471654, 1e-9);
    assert_close(core.p, 0.39063597557416996, 1e-9);

    let three: [&[f64]; 3] = [
        &[1.0, 2.0, 9.0, 20.0],
        &[3.0, 4.0, 5.0, 6.0, 25.0],
        &[7.0, 8.0, 10.0, 11.0, 12.0, 30.0],
    ];
    let core3 = mood_median(&three);
    assert_eq!(core3.above, [2, 1, 4]);
    assert_eq!(core3.below, [2, 4, 2]);
    assert_close(core3.chi2, 2.4107142857142865, 1e-9);
    assert_close(core3.p, 0.29958498576701215, 1e-9);

    let result = run(&dataset(grouped(&three)), &grouped_request(MOOD));
    let counts = table(&result, "counts");
    assert_eq!(numbers(counts, "above"), [2.0, 1.0, 4.0]);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "chi2")[0], 2.4107142857142865, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.29958498576701215, 1e-9);
}

#[test]
fn mood_all_tied() {
    let data = dataset(grouped(&[&[2.0, 2.0], &[2.0, 2.0]]));
    let result = run(&data, &grouped_request(MOOD));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "chi2")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
}

#[test]
fn jonckheere_anchors() {
    let untied: [&[f64]; 3] = [&[1.0, 3.0, 4.0], &[2.0, 5.0, 6.0], &[7.0, 8.0, 9.0]];
    let core = jonckheere(&untied);
    assert_close(core.statistic, 25.0, 1e-12);
    assert_close(core.expected, 13.5, 1e-12);
    assert_close(core.variance, 20.25, 1e-12);
    assert_close(core.z, 2.5555555555555554, 1e-12);
    assert_close(
        jonckheere_p(core.z, Alternative::TwoSided),
        0.010601843568486579,
        1e-9,
    );
    assert_close(
        jonckheere_p(core.z, Alternative::Greater),
        0.005300921784243289,
        1e-9,
    );

    let tied: [&[f64]; 3] = [&[1.0, 2.0, 2.0], &[2.0, 3.0], &[3.0, 4.0, 4.0, 5.0]];
    let core = jonckheere(&tied);
    assert_close(core.statistic, 24.5, 1e-12);
    assert_close(core.expected, 13.0, 1e-12);
    assert_close(core.variance, 18.607142857142858, 1e-9);
    assert_close(core.z, 2.665986797530424, 1e-9);
    assert_close(
        jonckheere_p(core.z, Alternative::TwoSided),
        0.007676270747428475,
        1e-9,
    );

    let result = run(&dataset(grouped(&untied)), &grouped_request(JONCKHEERE));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "j")[0], 25.0, 1e-12);
    assert_close(numbers(tests, "z")[0], 2.5555555555555554, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.010601843568486579, 1e-9);
}

#[test]
fn jonckheere_all_tied() {
    let data = dataset(grouped(&[&[2.0, 2.0], &[2.0, 2.0]]));
    let result = run(&data, &grouped_request(JONCKHEERE));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "z")[0].is_nan());
    assert!(numbers(tests, "p")[0].is_nan());
}

#[test]
fn runs_anchors() {
    let seq1 = [1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 1.0, 0.0];
    let core = runs_test(&seq1, 0.5);
    assert_eq!(core.runs, 6);
    assert_eq!((core.above, core.below, core.equal), (6, 4, 0));
    assert_close(core.expected, 5.8, 1e-12);
    assert_close(core.variance, 2.026666666666667, 1e-9);
    assert_close(core.z, -0.210731807605881, 1e-9);
    assert_close(core.p_asymptotic, 0.8330965530236863, 1e-9);
    assert_close(core.p_exact.expect("exact"), 1.0, 1e-12);

    let seq2 = [1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0, 1.0, 0.0];
    let core2 = runs_test(&seq2, 0.5);
    assert_eq!(core2.runs, 12);
    assert_close(core2.z, 2.7248853186877424, 1e-9);
    assert_close(core2.p_exact.expect("exact"), 4.0 / 924.0, 1e-9);

    let data = dataset(DatasetBuilder::new().numeric("x", &seq1));
    let request = MethodRequest::new(RUNS, "ds-1")
        .with_role("variables", &["x"])
        .with_option("split", "value")
        .with_option("test_value", 0.5);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_eq!(numbers(tests, "runs"), [6.0]);
    assert_close(numbers(tests, "p")[0], 1.0, 1e-12);
    assert_eq!(crate::texts(tests, "basis"), ["Exact"]);
}

#[test]
fn kolmogorov_sf_anchors() {
    assert_close(kolmogorov_sf(1.36), 0.049485876755, 1e-9);
    assert_close(kolmogorov_sf(1.0), 0.269999671677, 1e-9);
    assert_close(kolmogorov_sf(0.5), 0.963945243665, 1e-9);
    assert_close(kolmogorov_sf(2.0), 0.000670925256, 1e-9);
    assert_close(kolmogorov_sf(0.0), 1.0, 1e-12);
}

#[test]
fn ks_one_sample_anchor() {
    let values = [-1.5, -0.4, 0.2, 0.9, 1.4, 2.2, -0.9, 0.5];
    let law = Normal::standard();
    let core = ks_one_sample(&values, &|x| law.cdf(x));
    assert_close(core.d_plus, 0.06593987465324053, 1e-9);
    assert_close(core.d_minus, 0.204259709439103, 1e-9);
    assert_close(core.d, 0.204259709439103, 1e-9);
    assert_close(core.p, 0.8923219770818529, 1e-9);

    let data = dataset(DatasetBuilder::new().numeric("x", &values));
    let request = MethodRequest::new(KS_ONE, "ds-1").with_role("variables", &["x"]);
    let result = run(&data, &request);
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "d")[0], 0.204259709439103, 1e-9);
    assert_close(numbers(tests, "p")[0], 0.8923219770818529, 1e-9);
}

#[test]
fn ks_two_sample_anchors() {
    let first = [1.2, 2.5, 3.1, 4.0, 5.5, 7.9];
    let second = [0.5, 1.8, 4.4, 6.2, 8.8, 9.9, 11.0];
    let core = ks_two_sample(&first, &second);
    assert_close(core.d, 0.42857142857142855, 1e-12);
    assert_close(core.p_exact.expect("exact"), 0.43356643356643365, 1e-9);
    assert_close(core.p_asymptotic, 0.5930795499453452, 1e-9);

    let tied_first = [1.0, 2.0, 2.0, 5.0];
    let tied_second = [2.0, 2.0, 3.0, 4.0, 6.0];
    let tied = ks_two_sample(&tied_first, &tied_second);
    assert_close(tied.d, 0.35, 1e-12);
    assert_close(tied.p_exact.expect("exact"), 0.6825396825396826, 1e-9);
    assert_close(tied.p_asymptotic, 0.9483081109654531, 1e-9);

    let data = dataset(grouped(&[&first, &second]));
    let result = run(&data, &grouped_request(KS_TWO));
    let tests = table(&result, "tests");
    assert_close(numbers(tests, "d")[0], 0.42857142857142855, 1e-12);
    assert_close(numbers(tests, "p_exact")[0], 0.43356643356643365, 1e-9);
}

#[test]
fn ks_two_sample_three_groups_undefined() {
    let data = dataset(grouped(&[&[1.0, 2.0], &[3.0, 4.0], &[5.0, 6.0]]));
    let result = run(&data, &grouped_request(KS_TWO));
    let tests = table(&result, "tests");
    assert!(numbers(tests, "d")[0].is_nan());
    assert!(numbers(tests, "p_exact")[0].is_nan());
}
