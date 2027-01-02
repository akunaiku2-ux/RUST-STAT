use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::reliability::{
    cronbach_alpha, mcdonald_omega, split_half as split_half_kernel,
};

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table, texts};

const RATING: [f64; 30] = [
    43.0, 63.0, 71.0, 61.0, 81.0, 43.0, 58.0, 71.0, 72.0, 67.0, 64.0, 67.0, 69.0, 68.0, 77.0, 81.0,
    74.0, 65.0, 65.0, 50.0, 50.0, 64.0, 53.0, 40.0, 63.0, 66.0, 78.0, 48.0, 85.0, 82.0,
];
const COMPLAINTS: [f64; 30] = [
    51.0, 64.0, 70.0, 63.0, 78.0, 55.0, 67.0, 75.0, 82.0, 61.0, 53.0, 60.0, 62.0, 83.0, 77.0, 90.0,
    85.0, 60.0, 70.0, 58.0, 40.0, 61.0, 66.0, 37.0, 54.0, 77.0, 75.0, 57.0, 85.0, 82.0,
];
const PRIVILEGES: [f64; 30] = [
    30.0, 51.0, 68.0, 45.0, 56.0, 49.0, 42.0, 50.0, 72.0, 45.0, 53.0, 47.0, 57.0, 83.0, 54.0, 50.0,
    64.0, 65.0, 46.0, 68.0, 33.0, 52.0, 52.0, 42.0, 42.0, 66.0, 58.0, 44.0, 71.0, 39.0,
];
const LEARNING: [f64; 30] = [
    39.0, 54.0, 69.0, 47.0, 66.0, 44.0, 56.0, 55.0, 67.0, 47.0, 58.0, 39.0, 42.0, 45.0, 72.0, 72.0,
    69.0, 75.0, 57.0, 54.0, 34.0, 62.0, 50.0, 58.0, 48.0, 63.0, 74.0, 45.0, 71.0, 59.0,
];
const RAISES: [f64; 30] = [
    61.0, 63.0, 76.0, 54.0, 71.0, 54.0, 66.0, 70.0, 71.0, 62.0, 58.0, 59.0, 55.0, 59.0, 79.0, 60.0,
    79.0, 55.0, 75.0, 64.0, 43.0, 66.0, 63.0, 50.0, 66.0, 88.0, 80.0, 51.0, 77.0, 64.0,
];
const CRITICAL: [f64; 30] = [
    92.0, 73.0, 86.0, 84.0, 83.0, 49.0, 68.0, 66.0, 83.0, 80.0, 67.0, 74.0, 63.0, 77.0, 77.0, 54.0,
    79.0, 80.0, 85.0, 78.0, 64.0, 80.0, 80.0, 57.0, 75.0, 76.0, 78.0, 83.0, 74.0, 78.0,
];
const ADVANCE: [f64; 30] = [
    45.0, 47.0, 48.0, 35.0, 47.0, 34.0, 35.0, 41.0, 31.0, 41.0, 34.0, 41.0, 25.0, 35.0, 46.0, 36.0,
    63.0, 60.0, 46.0, 52.0, 33.0, 41.0, 37.0, 49.0, 33.0, 72.0, 49.0, 38.0, 55.0, 39.0,
];

const ALPHA: &str = "general.reliability.cronbach_alpha";
const OMEGA: &str = "general.reliability.mcdonald_omega";
const SPLIT_HALF: &str = "general.reliability.split_half";
const ITEM_ANALYSIS: &str = "general.reliability.item_analysis";
const ITEM_NAMES: [&str; 7] = [
    "rating",
    "complaints",
    "privileges",
    "learning",
    "raises",
    "critical",
    "advance",
];

fn attitude() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("rating", &RATING)
            .numeric("complaints", &COMPLAINTS)
            .numeric("privileges", &PRIVILEGES)
            .numeric("learning", &LEARNING)
            .numeric("raises", &RAISES)
            .numeric("critical", &CRITICAL)
            .numeric("advance", &ADVANCE),
    )
}

fn items_request(id: &str, items: &[&str]) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_role("items", items)
}

fn attitude_columns() -> Vec<&'static [f64]> {
    vec![
        &RATING,
        &COMPLAINTS,
        &PRIVILEGES,
        &LEARNING,
        &RAISES,
        &CRITICAL,
        &ADVANCE,
    ]
}

/// The R `attitude` ratings (30 companies, 7 items): alpha and its Feldt interval are the
/// values printed by MBESS to seven digits.
#[test]
fn alpha_attitude_mbess() {
    let found = cronbach_alpha(&attitude_columns(), 0.05);
    assert_close(found.alpha, 0.8431428, 1e-6);
    assert_printed(found.alpha, "0.8431428");
    assert_close(found.standardized, 0.839083803, 1e-9);
    assert_close(found.lower, 0.7393757, 1e-6);
    assert_close(found.upper, 0.9157731, 1e-6);

    let data = attitude();
    let result = run(&data, &items_request(ALPHA, &ITEM_NAMES));
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 30.0, 1e-12);
    assert_close(numbers(cases, "missing")[0], 0.0, 1e-12);
    let reliability = table(&result, "reliability");
    assert_close(numbers(reliability, "alpha")[0], 0.8431428, 1e-6);
    assert_close(
        numbers(reliability, "alpha_standardized")[0],
        0.839083803,
        1e-9,
    );
    assert_close(numbers(reliability, "ci_lower")[0], 0.7393757, 1e-6);
    assert_close(numbers(reliability, "ci_upper")[0], 0.9157731, 1e-6);

    let items = table(&result, "items");
    assert_eq!(texts(items, "item"), ITEM_NAMES);
    let rest = [
        0.6712620572236644,
        0.7421097102222386,
        0.5607111114802557,
        0.7144454981336763,
        0.7862755938343999,
        0.265034339196676,
        0.4608105494684965,
    ];
    let deleted = [
        0.8097602063089213,
        0.7969174572741397,
        0.8278477659386587,
        0.8030309750225743,
        0.7953865741982049,
        0.8638723114464368,
        0.8404648682654572,
    ];
    for (row, (want_rest, want_deleted)) in rest.iter().zip(&deleted).enumerate() {
        assert_close(numbers(items, "item_rest_r")[row], *want_rest, 1e-9);
        assert_close(numbers(items, "alpha_if_deleted")[row], *want_deleted, 1e-9);
    }
    assert_close(numbers(items, "mean")[0], 64.633333333, 1e-9);
    assert_close(numbers(items, "sd")[1], 13.314757, 1e-6);
}

/// A constructed four-item scale (six cases) with known alpha.
#[test]
fn alpha_small_scale() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0, 5.0, 2.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0, 5.0, 2.0])
            .numeric("c", &[1.0, 2.0, 3.0, 4.0, 5.0, 3.0])
            .numeric("d", &[2.0, 3.0, 3.0, 5.0, 4.0, 2.0]),
    );
    let result = run(&data, &items_request(ALPHA, &["a", "b", "c", "d"]));
    let reliability = table(&result, "reliability");
    assert_close(numbers(reliability, "alpha")[0], 0.963333333, 1e-9);
    assert_close(
        numbers(reliability, "alpha_standardized")[0],
        0.964796527,
        1e-9,
    );
    let lower = numbers(reliability, "ci_lower")[0];
    let upper = numbers(reliability, "ci_upper")[0];
    assert!(
        lower < 0.963333333 && 0.963333333 < upper,
        "{lower} .. {upper}"
    );
    let items = table(&result, "items");
    let rest = [0.965767127, 0.951274293, 0.874415102, 0.865285037];
    let deleted = [0.935251799, 0.939189189, 0.962389381, 0.966601179];
    for (row, (want_rest, want_deleted)) in rest.iter().zip(&deleted).enumerate() {
        assert_close(numbers(items, "item_rest_r")[row], *want_rest, 1e-9);
        assert_close(numbers(items, "alpha_if_deleted")[row], *want_deleted, 1e-9);
    }
}

/// One-factor omega on the attitude items: MBESS prints 0.86 (two digits); the
/// covariance-matrix ML optimum is 0.856329.
#[test]
fn omega_attitude_mbess() {
    let found = mcdonald_omega(&attitude_columns());
    assert_close(found.omega, 0.856329, 3e-3);
    assert_printed(found.omega, "0.86");
    assert_eq!(found.loadings.len(), 7);
    assert!(found.uniquenesses.iter().all(|&value| value > 0.0));

    let data = attitude();
    let result = run(&data, &items_request(OMEGA, &ITEM_NAMES));
    let reliability = table(&result, "reliability");
    let omega = numbers(reliability, "omega")[0];
    assert_close(omega, 0.856329, 3e-3);
    let lower = numbers(reliability, "ci_lower")[0];
    let upper = numbers(reliability, "ci_upper")[0];
    assert!(
        0.0 <= lower && lower < omega && omega < upper && upper <= 1.0,
        "{lower} .. {omega} .. {upper}"
    );
    let loadings = table(&result, "loadings");
    assert_eq!(texts(loadings, "item"), ITEM_NAMES);
    assert!(
        numbers(loadings, "uniqueness")
            .iter()
            .all(|&value| value > 0.0)
    );
}

/// Equicorrelated items (Walsh patterns, every inter-item correlation 0.5): the
/// one-factor fit is exact, so omega reduces to standardized alpha = 0.75 for k = 3.
#[test]
fn omega_equals_alpha_when_equicorrelated() {
    let mut items: Vec<Vec<f64>> = vec![Vec::new(), Vec::new(), Vec::new()];
    for i in 0..8usize {
        let bit = |b: usize| if (i >> b) & 1 == 1 { -1.0 } else { 1.0 };
        let f = bit(0);
        items[0].push(f + bit(1));
        items[1].push(f + bit(2));
        items[2].push(f + bit(0) * bit(1) * bit(2));
    }
    let refs: Vec<&[f64]> = items.iter().map(Vec::as_slice).collect();
    let alpha = cronbach_alpha(&refs, 0.05);
    assert_close(alpha.alpha, 0.75, 1e-12);
    assert_close(alpha.standardized, 0.75, 1e-12);
    let omega = mcdonald_omega(&refs);
    assert_close(omega.omega, 0.75, 1e-3);
}

/// Two items: alpha is defined, alpha-if-deleted and omega are not (omega needs three
/// items to be identified).
#[test]
fn two_items() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0, 4.0]),
    );
    let result = run(&data, &items_request(ALPHA, &["a", "b"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "alpha")[0].is_finite());
    let items = table(&result, "items");
    assert!(
        numbers(items, "alpha_if_deleted")
            .iter()
            .all(|value| value.is_nan())
    );
    assert!(
        numbers(items, "item_rest_r")
            .iter()
            .all(|value| value.is_finite())
    );

    let result = run(&data, &items_request(OMEGA, &["a", "b"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "omega")[0].is_nan());
}

/// A constant item, a single complete case, and weighted cases.
#[test]
fn undefined_cases() {
    let constant = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 2.0, 2.0, 2.0])
            .numeric("c", &[3.0, 3.0, 4.0, 5.0]),
    );
    let result = run(&constant, &items_request(ALPHA, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "alpha")[0].is_finite());
    assert!(numbers(reliability, "alpha_standardized")[0].is_nan());
    let items = table(&result, "items");
    assert_close(numbers(items, "sd")[1], 0.0, 1e-12);
    assert!(numbers(items, "item_rest_r")[1].is_nan());
    let result = run(&constant, &items_request(OMEGA, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "omega")[0].is_nan());

    let one = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0])
            .numeric("b", &[2.0])
            .numeric("c", &[3.0]),
    );
    let result = run(&one, &items_request(ALPHA, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "alpha")[0].is_nan());

    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0])
            .numeric("c", &[1.0, 2.0, 3.0, 4.0])
            .numeric("w", &[2.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let result = run(&weighted, &items_request(ALPHA, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "alpha")[0].is_nan());
    let result = run(&weighted, &items_request(OMEGA, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "omega")[0].is_nan());
}

/// Missing values: only complete cases count, and alpha matches the complete subset.
#[test]
fn missing_values_are_listwise() {
    let gappy: Vec<f64> = RATING
        .iter()
        .enumerate()
        .map(|(i, &value)| if i % 10 == 0 { f64::NAN } else { value })
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("rating", &gappy)
            .numeric("complaints", &COMPLAINTS)
            .numeric("privileges", &PRIVILEGES),
    );
    let result = run(
        &data,
        &items_request(ALPHA, &["rating", "complaints", "privileges"]),
    );
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 27.0, 1e-12);
    assert_close(numbers(cases, "missing")[0], 3.0, 1e-12);
    let keep: Vec<usize> = (0..30).filter(|&i| i % 10 != 0).collect();
    let subset: Vec<Vec<f64>> = [RATING.to_vec(), COMPLAINTS.to_vec(), PRIVILEGES.to_vec()]
        .iter()
        .map(|column| keep.iter().map(|&i| column[i]).collect())
        .collect();
    let refs: Vec<&[f64]> = subset.iter().map(Vec::as_slice).collect();
    let want = cronbach_alpha(&refs, 0.05).alpha;
    let reliability = table(&result, "reliability");
    assert_close(numbers(reliability, "alpha")[0], want, 1e-12);
}

/// The Feldt interval widens with the confidence level.
#[test]
fn feldt_interval_widens() {
    let data = attitude();
    let at95 = run(&data, &items_request(ALPHA, &ITEM_NAMES));
    let wide = run(
        &data,
        &items_request(ALPHA, &ITEM_NAMES).with_option("confidence_level", 99.0),
    );
    let t95 = table(&at95, "reliability");
    let t99 = table(&wide, "reliability");
    assert!(numbers(t99, "ci_lower")[0] < numbers(t95, "ci_lower")[0]);
    assert!(numbers(t99, "ci_upper")[0] > numbers(t95, "ci_upper")[0]);
}

/// All three profiles agree: no default depends on the profile.
#[test]
fn profiles_agree() {
    let data = attitude();
    let neutral = run(&data, &items_request(ALPHA, &ITEM_NAMES));
    for profile in [Profile::Spss, Profile::Stata] {
        let other = run(
            &data,
            &items_request(ALPHA, &ITEM_NAMES).with_profile(profile),
        );
        let a = table(&neutral, "reliability");
        let b = table(&other, "reliability");
        assert_close(numbers(b, "alpha")[0], numbers(a, "alpha")[0], 1e-12);
    }
}

/// One item, a repeated item, and a non-numeric item are validation errors.
#[test]
fn requests_that_make_no_sense() {
    let data = attitude();
    assert!(!issues(&data, &items_request(ALPHA, &["rating"])).is_empty());
    assert!(
        !issues(
            &data,
            &items_request(ALPHA, &["rating", "rating", "complaints"])
        )
        .is_empty()
    );
    assert!(!issues(&data, &items_request(OMEGA, &[])).is_empty());
}

fn small_case_k_columns() -> impl Strategy<Value = Vec<Vec<f64>>> {
    // Four items, 5 to 12 cases, small integer values (ties allowed).
    prop::collection::vec((-9_i64..=9, -9_i64..=9, -9_i64..=9, -9_i64..=9), 5..12).prop_map(
        |rows| {
            let mut cols: Vec<Vec<f64>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
            for (a, b, c, d) in rows {
                cols[0].push(a as f64);
                cols[1].push(b as f64);
                cols[2].push(c as f64);
                cols[3].push(d as f64);
            }
            cols
        },
    )
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 128, ..ProptestConfig::default() })]

    /// Shifting every item by its own constant does not change alpha or the item-rest
    /// correlations; scaling all items by one positive factor leaves both alphas and
    /// omega unchanged.
    #[test]
    fn shifts_and_common_scale_do_not_matter(cols in small_case_k_columns()) {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let base = cronbach_alpha(&refs, 0.05);
        let shifted: Vec<Vec<f64>> = cols
            .iter()
            .enumerate()
            .map(|(j, column)| column.iter().map(|value| value + 10.0 * (j as f64 + 1.0)).collect())
            .collect();
        let shifted_refs: Vec<&[f64]> = shifted.iter().map(Vec::as_slice).collect();
        let after_shift = cronbach_alpha(&shifted_refs, 0.05);
        if base.alpha.is_finite() && after_shift.alpha.is_finite() {
            prop_assert!((after_shift.alpha - base.alpha).abs() <= 1e-9 * (1.0 + base.alpha.abs()));
        }
        let scaled: Vec<Vec<f64>> = cols
            .iter()
            .map(|column| column.iter().map(|value| value * 7.5).collect())
            .collect();
        let scaled_refs: Vec<&[f64]> = scaled.iter().map(Vec::as_slice).collect();
        let after_scale = cronbach_alpha(&scaled_refs, 0.05);
        if base.alpha.is_finite() && after_scale.alpha.is_finite() {
            prop_assert!((after_scale.alpha - base.alpha).abs() <= 1e-9 * (1.0 + base.alpha.abs()));
        }
        if base.standardized.is_finite() && after_scale.standardized.is_finite() {
            prop_assert!((after_scale.standardized - base.standardized).abs()
                <= 1e-9 * (1.0 + base.standardized.abs()));
        }
    }

    /// Omega does not depend on the common unit of the items: scaling every item by
    /// one positive factor scales the loadings by that factor and the uniquenesses by
    /// its square, leaving the ratio unchanged. The items are built congenerically
    /// from the strategy columns so the one-factor model is well posed.
    #[test]
    fn omega_ignores_common_units(
        cols in prop::collection::vec((-3.0f64..3.0, -3.0f64..3.0, -3.0f64..3.0, -3.0f64..3.0), 16..=32)
            .prop_map(|rows| {
                let mut columns: Vec<Vec<f64>> = vec![Vec::new(), Vec::new(), Vec::new(), Vec::new()];
                for (a, b, c, d) in rows {
                    columns[0].push(a);
                    columns[1].push(b);
                    columns[2].push(c);
                    columns[3].push(d);
                }
                columns
            }),
    ) {
        // items_j = w_j * f + e_j with f = cols[0], e_j = cols[j + 1], w = (1, 2, 1).
        let weights = [1.0, 2.0, 1.0];
        let items: Vec<Vec<f64>> = (0..3)
            .map(|j| {
                cols[0]
                    .iter()
                    .zip(&cols[j + 1])
                    .map(|(f, e)| weights[j] * f + e)
                    .collect()
            })
            .collect();
        let refs: Vec<&[f64]> = items.iter().map(Vec::as_slice).collect();
        let base = mcdonald_omega(&refs);
        let scaled: Vec<Vec<f64>> = items
            .iter()
            .map(|column| column.iter().map(|value| value * 3.25).collect())
            .collect();
        let scaled_refs: Vec<&[f64]> = scaled.iter().map(Vec::as_slice).collect();
        let after = mcdonald_omega(&scaled_refs);
        if base.omega.is_finite() && after.omega.is_finite() {
            prop_assert!(
                (after.omega - base.omega).abs() <= 2e-3,
                "base omega {} scaled omega {}",
                base.omega,
                after.omega
            );
        }
    }

}

/// Split-half anchors on the R attitude data, recomputed with SciPy 1.17.1 from the raw
/// cases (half-score variances from the covariance matrix; the halves correlation also
/// by the direct row-sum correlation, which agrees).
#[test]
fn split_half_attitude() {
    let data = attitude();
    let result = run(&data, &items_request(SPLIT_HALF, &ITEM_NAMES));
    let reliability = table(&result, "reliability");
    assert_close(
        numbers(reliability, "halves_correlation")[0],
        0.8562073502258605,
        1e-9,
    );
    assert_close(
        numbers(reliability, "spearman_brown")[0],
        0.9225341663706679,
        1e-9,
    );
    assert_close(numbers(reliability, "lambda4")[0], 0.9052318984640282, 1e-9);
    assert_close(
        numbers(reliability, "ci_lower")[0],
        0.7171556607066504,
        1e-9,
    );
    assert_close(
        numbers(reliability, "ci_upper")[0],
        0.9296973380056399,
        1e-9,
    );
    assert_close(
        numbers(reliability, "sb_lower")[0],
        0.8352832269283308,
        1e-9,
    );
    assert_close(
        numbers(reliability, "sb_upper")[0],
        0.9635680370129864,
        1e-9,
    );
    let halves = table(&result, "halves");
    assert_close(numbers(halves, "n_items")[0], 4.0, 1e-12);
    assert_close(numbers(halves, "n_items")[1], 3.0, 1e-12);
    assert_close(numbers(halves, "mean")[0], 225.33333333333334, 1e-9);
    assert_close(numbers(halves, "mean")[1], 197.73333333333332, 1e-9);
    assert_close(numbers(halves, "sd")[0], 33.90588732657352, 1e-9);
    assert_close(numbers(halves, "sd")[1], 25.997258918285365, 1e-9);

    let result = run(
        &data,
        &items_request(SPLIT_HALF, &ITEM_NAMES).with_option("split", "first_second"),
    );
    let reliability = table(&result, "reliability");
    assert_close(
        numbers(reliability, "halves_correlation")[0],
        0.6104550414265429,
        1e-9,
    );
    assert_close(
        numbers(reliability, "spearman_brown")[0],
        0.7581149746171133,
        1e-9,
    );
    assert_close(numbers(reliability, "lambda4")[0], 0.7580579563486867, 1e-9);
    let halves = table(&result, "halves");
    assert_close(numbers(halves, "n_items")[0], 3.0, 1e-12);
    assert_close(numbers(halves, "n_items")[1], 4.0, 1e-12);
}

/// With two items the halves are the items themselves: the step-up is the standardized
/// alpha, and lambda 4 is 4c/(v1+v2+2c) of the two item variances and covariance.
#[test]
fn split_half_two_items() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0, 4.0]),
    );
    let result = run(&data, &items_request(SPLIT_HALF, &["a", "b"]));
    let reliability = table(&result, "reliability");
    assert_close(
        numbers(reliability, "halves_correlation")[0],
        0.8320502943378436,
        1e-9,
    );
    assert_close(
        numbers(reliability, "spearman_brown")[0],
        0.9083269131959839,
        1e-9,
    );
    assert_close(numbers(reliability, "lambda4")[0], 0.8823529411764706, 1e-9);
    let standardized = cronbach_alpha(
        &[
            &[1.0, 2.0, 3.0, 4.0, 5.0][..],
            &[2.0, 3.0, 3.0, 5.0, 4.0][..],
        ],
        0.05,
    )
    .standardized;
    assert_close(
        numbers(reliability, "spearman_brown")[0],
        standardized,
        1e-12,
    );
    let found = split_half_kernel(
        &[
            &[1.0, 2.0, 3.0, 4.0, 5.0][..],
            &[2.0, 3.0, 3.0, 5.0, 4.0][..],
        ],
        true,
        0.05,
    );
    assert_close(found.spearman_brown, standardized, 1e-12);
}

/// A constant half, too few cases for the interval, and a single case.
#[test]
fn split_half_undefined() {
    let constant = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 2.0, 2.0, 2.0])
            .numeric("c", &[3.0, 3.0, 4.0, 5.0]),
    );
    // Odd-even halves are {a, c} and {b} here: the second half is constant.
    let result = run(&constant, &items_request(SPLIT_HALF, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "halves_correlation")[0].is_nan());
    assert!(numbers(reliability, "spearman_brown")[0].is_nan());
    assert!(numbers(reliability, "lambda4")[0].is_finite());

    let three = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 4.0])
            .numeric("b", &[2.0, 3.0, 3.0])
            .numeric("c", &[3.0, 4.0, 5.0]),
    );
    let result = run(&three, &items_request(SPLIT_HALF, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "halves_correlation")[0].is_finite());
    assert!(numbers(reliability, "ci_lower")[0].is_nan());
    assert!(numbers(reliability, "sb_upper")[0].is_nan());

    let one = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0])
            .numeric("b", &[2.0])
            .numeric("c", &[3.0]),
    );
    let result = run(&one, &items_request(SPLIT_HALF, &["a", "b", "c"]));
    let reliability = table(&result, "reliability");
    assert!(numbers(reliability, "halves_correlation")[0].is_nan());
    assert!(numbers(reliability, "lambda4")[0].is_nan());
}

/// Item-analysis anchors on the R attitude data, recomputed with SciPy 1.17.1 from the
/// raw cases (item-total from the covariance sums; alpha if deleted from the reduced
/// covariance matrices).
#[test]
fn item_analysis_attitude() {
    let data = attitude();
    let result = run(&data, &items_request(ITEM_ANALYSIS, &ITEM_NAMES));
    let items = table(&result, "items");
    let want: [[f64; 6]; 7] = [
        [
            64.63333333333334,
            12.172561947585896,
            0.7788257018601698,
            0.6712620572236644,
            0.8097602063089214,
            0.4628128338714564,
        ],
        [
            66.6,
            13.314757174679894,
            0.8367805505645685,
            0.7421097102222386,
            0.7969174572741397,
            0.510322146874718,
        ],
        [
            53.13333333333333,
            12.235429993524411,
            0.697276803370625,
            0.5607111114802557,
            0.8278477659386587,
            0.402290090726265,
        ],
        [
            56.36666666666667,
            11.737012876552868,
            0.8066859225517263,
            0.7144454981336763,
            0.8030309750225743,
            0.5002740573104358,
        ],
        [
            64.63333333333334,
            10.397225536198334,
            0.8501304438595413,
            0.7862755938343999,
            0.7953865741982049,
            0.5493663186767531,
        ],
        [
            74.76666666666667,
            9.894907548951574,
            0.42070098853400534,
            0.265034339196676,
            0.8638723114464368,
            0.2112629907504994,
        ],
        [
            42.93333333333333,
            10.288706005342354,
            0.595344985705998,
            0.4608105494684965,
            0.8404648682654573,
            0.35201806033789174,
        ],
    ];
    for (row, values) in want.iter().enumerate() {
        assert_close(numbers(items, "mean")[row], values[0], 1e-9);
        assert_close(numbers(items, "sd")[row], values[1], 1e-9);
        assert_close(numbers(items, "item_total_r")[row], values[2], 1e-9);
        assert_close(numbers(items, "item_rest_r")[row], values[3], 1e-9);
        assert_close(numbers(items, "alpha_if_deleted")[row], values[4], 1e-9);
        assert_close(numbers(items, "mean_inter_item_r")[row], values[5], 1e-9);
    }
}

/// Two items: alpha if deleted is undefined, and the mean inter-item correlation is the
/// single item-rest correlation.
#[test]
fn item_analysis_two_items() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0, 5.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0, 4.0]),
    );
    let result = run(&data, &items_request(ITEM_ANALYSIS, &["a", "b"]));
    let items = table(&result, "items");
    assert!(
        numbers(items, "alpha_if_deleted")
            .iter()
            .all(|value| value.is_nan())
    );
    assert_close(numbers(items, "item_total_r")[0], 0.9701425001453319, 1e-9);
    assert_close(numbers(items, "item_rest_r")[0], 0.8320502943378436, 1e-9);
    assert_close(
        numbers(items, "mean_inter_item_r")[0],
        0.8320502943378436,
        1e-9,
    );
    assert_close(
        numbers(items, "mean_inter_item_r")[1],
        0.8320502943378436,
        1e-9,
    );
}

/// One item and a repeated item are validation errors for the new methods too.
#[test]
fn new_methods_validation() {
    let data = attitude();
    assert!(!issues(&data, &items_request(SPLIT_HALF, &["rating"])).is_empty());
    assert!(!issues(&data, &items_request(ITEM_ANALYSIS, &["rating"])).is_empty());
    assert!(
        !issues(
            &data,
            &items_request(SPLIT_HALF, &["rating", "rating", "complaints"])
        )
        .is_empty()
    );
    assert!(
        !issues(
            &data,
            &items_request(ITEM_ANALYSIS, &["rating", "rating", "complaints"])
        )
        .is_empty()
    );
}
