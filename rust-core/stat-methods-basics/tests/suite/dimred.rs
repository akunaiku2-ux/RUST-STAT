use proptest::prelude::*;
use stat_contract::{MethodRequest, Profile};
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::dimred::{
    canonical_correlations, classical_scaling, correspondence, percentile, principal_components,
    principal_factors,
};

use crate::{assert_close, assert_printed, dataset, issues, numbers, run, table, texts};

const MURDER: [f64; 50] = [
    13.2, 10.0, 8.1, 8.8, 9.0, 7.9, 3.3, 5.9, 15.4, 17.4, 5.3, 2.6, 10.4, 7.2, 2.2, 6.0, 9.7, 15.4,
    2.1, 11.3, 4.4, 12.1, 2.7, 16.1, 9.0, 6.0, 4.3, 12.2, 2.1, 7.4, 11.4, 11.1, 13.0, 0.8, 7.3,
    6.6, 4.9, 6.3, 3.4, 14.4, 3.8, 13.2, 12.7, 3.2, 2.2, 8.5, 4.0, 5.7, 2.6, 6.8,
];
const ASSAULT: [f64; 50] = [
    236.0, 263.0, 294.0, 190.0, 276.0, 204.0, 110.0, 238.0, 335.0, 211.0, 46.0, 120.0, 249.0,
    113.0, 56.0, 115.0, 109.0, 249.0, 83.0, 300.0, 149.0, 255.0, 72.0, 259.0, 178.0, 109.0, 102.0,
    252.0, 57.0, 159.0, 285.0, 254.0, 337.0, 45.0, 120.0, 151.0, 159.0, 106.0, 174.0, 279.0, 86.0,
    188.0, 201.0, 120.0, 48.0, 156.0, 145.0, 81.0, 53.0, 161.0,
];
const URBANPOP: [f64; 50] = [
    58.0, 48.0, 80.0, 50.0, 91.0, 78.0, 77.0, 72.0, 80.0, 60.0, 83.0, 54.0, 83.0, 65.0, 57.0, 66.0,
    52.0, 66.0, 51.0, 67.0, 85.0, 74.0, 66.0, 44.0, 70.0, 53.0, 62.0, 81.0, 56.0, 89.0, 70.0, 86.0,
    45.0, 44.0, 75.0, 68.0, 67.0, 72.0, 87.0, 48.0, 45.0, 59.0, 80.0, 80.0, 32.0, 63.0, 73.0, 39.0,
    66.0, 60.0,
];
const RAPE: [f64; 50] = [
    21.2, 44.5, 31.0, 19.5, 40.6, 38.7, 11.1, 15.8, 31.9, 25.8, 20.2, 14.2, 24.0, 21.0, 11.3, 18.0,
    16.3, 22.2, 7.8, 27.8, 16.3, 35.1, 14.9, 17.1, 28.2, 16.4, 16.5, 46.0, 9.5, 18.8, 32.1, 26.1,
    16.1, 7.3, 21.4, 20.0, 29.3, 14.9, 8.3, 22.5, 12.8, 26.9, 25.5, 22.9, 11.2, 20.7, 26.2, 9.3,
    10.8, 15.6,
];

const PCA: &str = "general.dimred.pca";
const CCA: &str = "general.dimred.cca";
const CORRESPONDENCE: &str = "general.dimred.correspondence";
const MDS: &str = "general.dimred.mds";
const PARALLEL: &str = "general.dimred.parallel_analysis";
const EFA: &str = "general.dimred.efa";
const VARIABLES: [&str; 4] = ["Murder", "Assault", "UrbanPop", "Rape"];

fn usarrests() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric("Murder", &MURDER)
            .numeric("Assault", &ASSAULT)
            .numeric("UrbanPop", &URBANPOP)
            .numeric("Rape", &RAPE),
    )
}

fn usarrests_columns() -> Vec<&'static [f64]> {
    vec![&MURDER, &ASSAULT, &URBANPOP, &RAPE]
}

fn variables_request(id: &str, variables: &[&str]) -> MethodRequest {
    MethodRequest::new(id, "ds-1").with_role("variables", variables)
}

/// R `prcomp(USArrests, scale = TRUE)` printed standard deviations and proportions.
#[test]
fn pca_usarrests_correlation_printed() {
    let found = principal_components(&usarrests_columns(), true);
    let want_eigenvalues = [
        2.480241579149493,
        0.9897651525398417,
        0.35656318058082986,
        0.1734300877298358,
    ];
    assert_eq!(found.eigenvalues.len(), 4);
    for (got, want) in found.eigenvalues.iter().zip(&want_eigenvalues) {
        assert_close(*got, *want, 1e-9);
    }
    for (got, printed) in found
        .eigenvalues
        .iter()
        .zip(["1.5749", "0.9949", "0.59713", "0.41645"])
    {
        assert_printed(got.sqrt(), printed);
    }
    let total: f64 = found.eigenvalues.iter().sum();
    assert_close(total, 4.0, 1e-9);
    assert_close(found.eigenvalues[0] / total, 0.620060, 1e-5);
    assert_close(
        (found.eigenvalues[0] + found.eigenvalues[1]) / total,
        0.867500,
        1e-5,
    );
    // Murder loading on PC1: eigenvector absolute value 0.536 as printed, scaled by sdev.
    assert_close(found.loadings[0][0], 0.8439764403377671, 1e-9);
    assert_close(
        (found.loadings[0][0] / found.eigenvalues[0].sqrt()).abs(),
        0.536,
        2e-3,
    );

    let data = usarrests();
    let result = run(&data, &variables_request(PCA, &VARIABLES));
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 50.0, 1e-12);
    assert_close(numbers(cases, "missing")[0], 0.0, 1e-12);
    let eigenvalues = table(&result, "eigenvalues");
    assert_close(
        numbers(eigenvalues, "eigenvalue")[0],
        2.480241579149493,
        1e-9,
    );
    assert_close(numbers(eigenvalues, "proportion")[0], 0.620060, 1e-5);
    assert_close(numbers(eigenvalues, "cumulative")[1], 0.867500, 1e-5);
    assert_close(numbers(eigenvalues, "cumulative")[3], 1.0, 1e-12);
    let loadings = table(&result, "loadings");
    assert_eq!(texts(loadings, "variable"), VARIABLES);
    assert_close(numbers(loadings, "component1")[0], 0.8439764403377671, 1e-9);
    assert_close(numbers(loadings, "component1")[1], 0.9184432365997454, 1e-9);
}

/// R `prcomp(USArrests)` without scaling: printed standard deviations 83.732, 14.2124,
/// 6.4894, 2.48279.
#[test]
fn pca_usarrests_covariance_printed() {
    let found = principal_components(&usarrests_columns(), false);
    let want = [
        7011.114851023598,
        201.99236632261423,
        42.11265075533867,
        6.164246184163199,
    ];
    for (got, want) in found.eigenvalues.iter().zip(&want) {
        assert_close(*got, *want, 1e-9);
    }
    assert_printed(found.eigenvalues[0].sqrt(), "83.732");
    assert_printed(found.eigenvalues[1].sqrt(), "14.2124");
    assert_close(found.loadings[1][0], 83.33226667014013, 1e-9);

    let data = usarrests();
    let result = run(
        &data,
        &variables_request(PCA, &VARIABLES).with_option("correlation", false),
    );
    let eigenvalues = table(&result, "eigenvalues");
    assert_close(numbers(eigenvalues, "proportion")[0], 0.965530, 1e-5);
}

/// The `components` option limits the printed loadings; 0 prints all of them.
#[test]
fn pca_components_option() {
    let data = usarrests();
    let two = run(
        &data,
        &variables_request(PCA, &VARIABLES).with_option("components", 2),
    );
    let loadings = table(&two, "loadings");
    let keys: Vec<&str> = loadings.columns.iter().map(|c| c.key.as_str()).collect();
    assert!(keys.contains(&"component1") && keys.contains(&"component2"));
    assert!(!keys.contains(&"component3"));
    // Eigenvalues are always complete.
    assert_eq!(numbers(table(&two, "eigenvalues"), "eigenvalue").len(), 4);
    // A request for more components than variables is a validation error.
    let too_many = variables_request(PCA, &VARIABLES).with_option("components", 5);
    assert!(!issues(&data, &too_many).is_empty());
}

/// Each printed component's largest-absolute loading is positive (the deterministic
/// sign convention of the symmetric eigensolver).
#[test]
fn pca_sign_convention() {
    let found = principal_components(&usarrests_columns(), true);
    for j in 0..4 {
        let column: Vec<f64> = found.loadings.iter().map(|row| row[j]).collect();
        let biggest = column
            .iter()
            .copied()
            .max_by(|a, b| a.abs().partial_cmp(&b.abs()).expect("finite"))
            .expect("rows");
        assert!(biggest > 0.0, "component {j} largest loading {biggest}");
    }
}

/// Unrotated two-factor principal-axis solution on USArrests (algorithm fixture).
#[test]
fn efa_usarrests_unrotated() {
    let found = principal_factors(&usarrests_columns(), 2, false);
    let want = [
        [0.8675097051598778, -0.3843858023323459],
        [0.8924243602291041, -0.07202794155523028],
        [0.33682169985845845, 0.5791667393768032],
        [0.7667639235592848, 0.2643081812077158],
    ];
    for (row, want_row) in found.loadings.iter().zip(&want) {
        for (got, want) in row.iter().zip(want_row) {
            assert_close(*got, *want, 1e-7);
        }
    }
    let want_h2 = [
        0.9003255335812594,
        0.8016092630950095,
        0.44888296949589934,
        0.6577857291253595,
    ];
    for (got, want) in found.communalities.iter().zip(&want_h2) {
        assert_close(*got, *want, 1e-7);
    }
}

/// Varimax rotation of the same solution: communalities are preserved, the sums of
/// squared loadings are redistributed, and simple structure emerges (Murder/Assault
/// on factor 1, UrbanPop on factor 2). Values pin the specified algorithm.
#[test]
fn efa_usarrests_varimax() {
    let plain = principal_factors(&usarrests_columns(), 2, false);
    let found = principal_factors(&usarrests_columns(), 2, true);
    let want = [
        [0.9487383435387444, 0.01486906455090187],
        [0.840358746391449, 0.30887932993064077],
        [0.06287772199567832, 0.6670302553651772],
        [0.5852295595353478, 0.561508763753],
    ];
    for (row, want_row) in found.loadings.iter().zip(&want) {
        for (got, want) in row.iter().zip(want_row) {
            assert_close(*got, *want, 1e-7);
        }
    }
    assert_close(found.ss_loadings[0], 1.9527545124145513, 1e-7);
    assert_close(found.ss_loadings[1], 0.8558489828829763, 1e-7);
    for (before, after) in plain.communalities.iter().zip(&found.communalities) {
        assert_close(*after, *before, 1e-12);
    }

    let data = usarrests();
    let result = run(
        &data,
        &variables_request(EFA, &VARIABLES).with_option("factors", 2),
    );
    let loadings = table(&result, "loadings");
    assert_eq!(texts(loadings, "variable"), VARIABLES);
    assert_close(numbers(loadings, "factor1")[0], 0.9487383435387444, 1e-7);
    assert_close(
        numbers(loadings, "communality")[0],
        0.9003255335812594,
        1e-7,
    );
    assert_close(
        numbers(loadings, "uniqueness")[0],
        1.0 - 0.9003255335812594,
        1e-7,
    );
    let factors = table(&result, "factors");
    assert_close(
        numbers(factors, "proportion")[0],
        1.9527545124145513 / 4.0,
        1e-7,
    );
    assert_close(
        numbers(factors, "cumulative")[1],
        (1.9527545124145513 + 0.8558489828829763) / 4.0,
        1e-7,
    );
}

/// One-factor extraction: loadings are the first principal-axis loadings.
#[test]
fn efa_one_factor() {
    let found = principal_factors(&usarrests_columns(), 1, true);
    let want = [
        0.7741018959458635,
        0.9628017130327046,
        0.2929032704293389,
        0.7427023702880279,
    ];
    for (row, want) in found.loadings.iter().zip(&want) {
        assert_close(row[0], *want, 1e-7);
    }
}

/// Orthogonal Walsh patterns give exact simple structure: three items built on the
/// first pattern and three on the second (plus orthogonal noise at half amplitude)
/// must split across the two rotated factors.
#[test]
fn efa_recovers_simple_structure() {
    let sign = |i: usize, mask: usize| {
        let parity = (i & mask).count_ones() % 2;
        if parity == 1 { -1.0 } else { 1.0 }
    };
    let mut columns: Vec<Vec<f64>> = Vec::new();
    // Two block factors (masks 1 and 2) and six distinct noise patterns.
    let noise_masks = [4usize, 8, 3, 5, 6, 9];
    for (block, &mask) in [1usize, 2].iter().enumerate() {
        for slot in 0..3 {
            let noise = noise_masks[block * 3 + slot];
            columns.push(
                (0..16)
                    .map(|i| sign(i, mask) + 0.5 * sign(i, noise))
                    .collect(),
            );
        }
    }
    let refs: Vec<&[f64]> = columns.iter().map(Vec::as_slice).collect();
    let found = principal_factors(&refs, 2, true);
    assert_eq!(found.loadings.len(), 6);
    for row in &found.loadings {
        let dominant = row.iter().map(|value| value.abs()).fold(0.0_f64, f64::max);
        let minor = row
            .iter()
            .map(|value| value.abs())
            .fold(f64::INFINITY, f64::min);
        assert!(dominant > 0.7 && minor < 0.35, "row {row:?}");
    }
    let first_block_factors: Vec<usize> = found.loadings[..3]
        .iter()
        .map(|row| if row[0].abs() >= row[1].abs() { 0 } else { 1 })
        .collect();
    assert!(
        first_block_factors
            .iter()
            .all(|&factor| factor == first_block_factors[0])
    );
}

/// A constant variable, a single complete case, and weighted cases.
#[test]
fn undefined_cases() {
    let constant = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 2.0, 2.0, 2.0])
            .numeric("c", &[3.0, 3.0, 4.0, 5.0]),
    );
    // Correlation form and EFA need every variable to vary.
    let found = run(&constant, &variables_request(PCA, &["a", "b", "c"]));
    assert!(
        numbers(table(&found, "eigenvalues"), "eigenvalue")
            .iter()
            .all(|v| v.is_nan())
    );
    let found = run(&constant, &variables_request(EFA, &["a", "b", "c"]));
    assert!(
        numbers(table(&found, "loadings"), "factor1")
            .iter()
            .all(|v| v.is_nan())
    );
    // Covariance form still runs.
    let found = run(
        &constant,
        &variables_request(PCA, &["a", "b", "c"]).with_option("correlation", false),
    );
    assert!(numbers(table(&found, "eigenvalues"), "eigenvalue")[0].is_finite());

    let one = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0])
            .numeric("b", &[2.0]),
    );
    let found = run(&one, &variables_request(PCA, &["a", "b"]));
    assert!(numbers(table(&found, "eigenvalues"), "eigenvalue")[0].is_nan());

    let weighted = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 3.0, 3.0, 5.0])
            .numeric("c", &[1.0, 2.0, 3.0, 4.0])
            .numeric("w", &[2.0, 1.0, 1.0, 3.0])
            .weight("w"),
    );
    let found = run(&weighted, &variables_request(PCA, &["a", "b", "c"]));
    assert!(numbers(table(&found, "eigenvalues"), "eigenvalue")[0].is_nan());
    let found = run(&weighted, &variables_request(EFA, &["a", "b", "c"]));
    assert!(numbers(table(&found, "loadings"), "factor1")[0].is_nan());
}

/// Missing values: only complete cases count.
#[test]
fn missing_values_are_listwise() {
    let gappy: Vec<f64> = MURDER
        .iter()
        .enumerate()
        .map(|(i, &value)| if i % 10 == 0 { f64::NAN } else { value })
        .collect();
    let data = dataset(
        DatasetBuilder::new()
            .numeric("Murder", &gappy)
            .numeric("Assault", &ASSAULT)
            .numeric("UrbanPop", &URBANPOP)
            .numeric("Rape", &RAPE),
    );
    let result = run(&data, &variables_request(PCA, &VARIABLES));
    let cases = table(&result, "cases");
    assert_close(numbers(cases, "n")[0], 45.0, 1e-12);
    assert_close(numbers(cases, "missing")[0], 5.0, 1e-12);
}

/// One variable, a repeated variable, too many factors, and too many components are
/// validation errors.
#[test]
fn requests_that_make_no_sense() {
    let data = usarrests();
    assert!(!issues(&data, &variables_request(PCA, &["Murder"])).is_empty());
    assert!(
        !issues(
            &data,
            &variables_request(PCA, &["Murder", "Murder", "Rape"])
        )
        .is_empty()
    );
    assert!(!issues(&data, &variables_request(EFA, &[])).is_empty());
    let four_factors = variables_request(EFA, &VARIABLES).with_option("factors", 4);
    assert!(!issues(&data, &four_factors).is_empty());
    let zero_factors = variables_request(EFA, &VARIABLES).with_option("factors", 0);
    assert!(!issues(&data, &zero_factors).is_empty());
}

/// All three profiles agree: no default depends on the profile.
#[test]
fn profiles_agree() {
    let data = usarrests();
    let neutral = run(
        &data,
        &variables_request(EFA, &VARIABLES).with_option("factors", 2),
    );
    for profile in [Profile::Spss, Profile::Stata] {
        let other = run(
            &data,
            &variables_request(EFA, &VARIABLES)
                .with_option("factors", 2)
                .with_profile(profile),
        );
        let a = numbers(table(&neutral, "loadings"), "factor1");
        let b = numbers(table(&other, "loadings"), "factor1");
        for (x, y) in a.iter().zip(&b) {
            assert_close(*y, *x, 1e-12);
        }
    }
}

fn small_columns() -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec((-9_i64..=9, -9_i64..=9, -9_i64..=9, -9_i64..=9), 6..16).prop_map(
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

    /// Correlation-form eigenvalues are nonnegative (up to rounding) and sum to the
    /// number of variables; loadings reproduce the correlation matrix via V diag(e) V'.
    #[test]
    fn pca_eigenvalues_sum_to_variables(cols in small_columns()) {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let found = principal_components(&refs, true);
        if found.eigenvalues.len() == 4 {
            let sum: f64 = found.eigenvalues.iter().sum();
            prop_assert!((sum - 4.0).abs() <= 1e-9, "sum {sum}");
            prop_assert!(found.eigenvalues.iter().all(|&e| e >= -1e-9));
            // With all components retained the squared loadings sum to one per
            // variable (correlation form).
            for (i, row) in found.loadings.iter().enumerate() {
                let ss: f64 = row.iter().map(|value| value * value).sum();
                prop_assert!((ss - 1.0).abs() <= 1e-9, "row {i} {ss}");
            }
        }
    }

    /// Varimax preserves every communality and the total sum of squared loadings.
    #[test]
    fn varimax_preserves_communalities(cols in small_columns()) {
        let refs: Vec<&[f64]> = cols.iter().map(Vec::as_slice).collect();
        let plain = principal_factors(&refs, 2, false);
        let rotated = principal_factors(&refs, 2, true);
        if plain.communalities.len() == 4 && rotated.communalities.len() == 4 {
            for (before, after) in plain.communalities.iter().zip(&rotated.communalities) {
                prop_assert!((after - before).abs() <= 1e-9);
                prop_assert!((0.0..=1.0).contains(before));
            }
            let total_before: f64 = plain.ss_loadings.iter().sum();
            let total_after: f64 = rotated.ss_loadings.iter().sum();
            prop_assert!((total_after - total_before).abs() <= 1e-9);
        }
    }
}

fn cca_request(first: &[&str], second: &[&str]) -> MethodRequest {
    MethodRequest::new(CCA, "ds-1")
        .with_role("first_set", first)
        .with_role("second_set", second)
}

/// Canonical correlations on USArrests, recomputed with NumPy 2.4.6 by the
/// eigenvalue route; loadings and weights by the whitening route.
#[test]
fn cca_usarrests() {
    let found = canonical_correlations(&[&MURDER, &ASSAULT], &[&URBANPOP, &RAPE]);
    assert_close(found.correlations[0], 0.6683860048360708, 1e-9);
    assert_close(found.correlations[1], 0.27365477256136034, 1e-9);
    assert_close(found.loadings_first[0][0], 0.8590589459493839, 1e-9);
    assert_close(found.loadings_first[1][0], 0.9946997301783093, 1e-9);
    // Second root of the second set is sign-flipped by the orientation rule.
    assert_close(found.loadings_second[0][1], 0.936853345782217, 1e-9);
    assert_close(found.weights_first[0][0], 0.17208940671540876, 1e-9);

    let data = usarrests();
    let result = run(
        &data,
        &cca_request(&["Murder", "Assault"], &["UrbanPop", "Rape"]),
    );
    let canonical = table(&result, "canonical");
    assert_close(
        numbers(canonical, "correlation")[0],
        0.6683860048360708,
        1e-9,
    );
    assert_close(
        numbers(canonical, "squared")[0],
        0.6683860048360708 * 0.6683860048360708,
        1e-9,
    );
    let loadings = table(&result, "loadings");
    assert_eq!(texts(loadings, "variable"), VARIABLES);
    assert_close(numbers(loadings, "canonical1")[1], 0.9946997301783093, 1e-9);
    assert_close(numbers(loadings, "canonical1")[3], 0.9977796968939148, 1e-9);
    assert_close(numbers(loadings, "canonical2")[2], 0.936853345782217, 1e-9);
    let weights = table(&result, "weights");
    assert_close(numbers(weights, "canonical1")[0], 0.17208940671540876, 1e-9);
}

/// One variable per set: the canonical correlation is the absolute Pearson value.
#[test]
fn cca_single_variables() {
    let found = canonical_correlations(&[&MURDER], &[&ASSAULT]);
    assert_close(found.correlations[0], 0.8018733117249398, 1e-9);
    let data = usarrests();
    let result = run(&data, &cca_request(&["Murder"], &["Assault"]));
    let canonical = table(&result, "canonical");
    assert_eq!(numbers(canonical, "correlation").len(), 1);
    assert_close(
        numbers(canonical, "correlation")[0],
        0.8018733117249398,
        1e-9,
    );
}

/// A constant variable in either set leaves the correlations undefined.
#[test]
fn cca_undefined_cases() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("a", &[1.0, 2.0, 3.0, 4.0])
            .numeric("b", &[2.0, 2.0, 2.0, 2.0])
            .numeric("c", &[3.0, 4.0, 5.0, 6.0]),
    );
    let result = run(&data, &cca_request(&["a", "b"], &["c"]));
    let canonical = table(&result, "canonical");
    assert!(numbers(canonical, "correlation")[0].is_nan());
    assert!(numbers(canonical, "squared")[0].is_nan());
}

fn table_dataset(cells: &[&[f64]]) -> stat_data::Dataset {
    let (mut rows, mut columns) = (Vec::new(), Vec::new());
    for (i, line) in cells.iter().enumerate() {
        for (j, &count) in line.iter().enumerate() {
            for _ in 0..count as usize {
                rows.push(format!("r{}", i + 1));
                columns.push(format!("c{}", j + 1));
            }
        }
    }
    let row_refs: Vec<Option<&str>> = rows.iter().map(|s| Some(s.as_str())).collect();
    let column_refs: Vec<Option<&str>> = columns.iter().map(|s| Some(s.as_str())).collect();
    dataset(
        DatasetBuilder::new()
            .text("row", &row_refs)
            .text("column", &column_refs),
    )
}

fn correspondence_request() -> MethodRequest {
    MethodRequest::new(CORRESPONDENCE, "ds-1")
        .with_role("row", &["row"])
        .with_role("column", &["column"])
}

/// A 3 x 3 table recomputed with NumPy 2.4.6; total inertia is chi-squared over n.
#[test]
fn correspondence_three_by_three() {
    let counts = vec![
        vec![10.0, 3.0, 5.0],
        vec![4.0, 12.0, 2.0],
        vec![6.0, 2.0, 14.0],
    ];
    let found = correspondence(&counts);
    assert_close(found.singular_values[0], 0.5763916808803266, 1e-9);
    assert_close(found.singular_values[1], 0.2889121360900787, 1e-9);
    assert_close(
        found.inertia.iter().sum::<f64>(),
        0.41569759216818036,
        1e-9,
    );
    // Dimension 1 is flipped by the orientation rule (largest row coordinate first).
    assert_close(found.row_coordinates[1][0], 0.8238142183008729, 1e-9);
    assert_close(found.row_coordinates[0][1], 0.4238311813970912, 1e-9);
    assert_close(found.col_coordinates[1][0], 0.8500669809921971, 1e-9);

    let data = table_dataset(&[&[10.0, 3.0, 5.0], &[4.0, 12.0, 2.0], &[6.0, 2.0, 14.0]]);
    let result = run(&data, &correspondence_request());
    let inertia = table(&result, "inertia");
    assert_eq!(numbers(inertia, "dimension").len(), 2);
    assert_close(
        numbers(inertia, "singular_value")[0],
        0.5763916808803266,
        1e-9,
    );
    assert_close(
        numbers(inertia, "proportion")[0],
        0.3322273697880482 / 0.41569759216818036,
        1e-9,
    );
    assert_close(numbers(inertia, "cumulative")[1], 1.0, 1e-9);
    let rows = table(&result, "rows");
    assert_eq!(texts(rows, "category"), ["r1", "r2", "r3"]);
    assert_close(numbers(rows, "mass")[2], 0.3793103448275862, 1e-9);
    assert_close(numbers(rows, "dimension1")[1], 0.8238142183008729, 1e-9);
    let columns = table(&result, "columns");
    assert_eq!(texts(columns, "category"), ["c1", "c2", "c3"]);
    assert_close(numbers(columns, "dimension1")[1], 0.8500669809921971, 1e-9);
}

/// One non-empty row leaves the table without an analysis.
#[test]
fn correspondence_undefined_cases() {
    let data = table_dataset(&[&[4.0, 6.0, 0.0], &[0.0, 0.0, 0.0], &[0.0, 0.0, 0.0]]);
    let result = run(&data, &correspondence_request());
    let inertia = table(&result, "inertia");
    assert!(numbers(inertia, "singular_value").is_empty());
    let rows = table(&result, "rows");
    assert_eq!(texts(rows, "category"), ["r1"]);
    assert!(numbers(rows, "mass")[0].is_nan());
}

/// Classical scaling of the first eight USArrests cases, recomputed with NumPy 2.4.6.
#[test]
fn mds_eight_cases() {
    let columns: Vec<&[f64]> = vec![
        &MURDER[..8],
        &ASSAULT[..8],
        &URBANPOP[..8],
        &RAPE[..8],
    ];
    let found = classical_scaling(&columns);
    let want = [
        24461.109285066883,
        1683.7727440612427,
        649.4430262855869,
        24.764944586294572,
    ];
    for (got, expected) in found.eigenvalues.iter().zip(&want) {
        assert_close(*got, *expected, 1e-9);
    }
    assert_close(found.coordinates[6][0], 117.43238390790704, 1e-9);
    // Dimension 2 is sign-flipped by the orientation rule.
    assert_close(found.coordinates[1][1], 21.63648434139419, 1e-9);

    let data = dataset(
        DatasetBuilder::new()
            .numeric("Murder", &MURDER[..8])
            .numeric("Assault", &ASSAULT[..8])
            .numeric("UrbanPop", &URBANPOP[..8])
            .numeric("Rape", &RAPE[..8]),
    );
    let result = run(&data, &variables_request(MDS, &VARIABLES));
    let coordinates = table(&result, "coordinates");
    assert_eq!(numbers(coordinates, "case").len(), 8);
    assert_close(numbers(coordinates, "dimension1")[6], 117.43238390790704, 1e-9);
    let eigenvalues = table(&result, "eigenvalues");
    assert_close(numbers(eigenvalues, "eigenvalue")[0], 24461.109285066883, 1e-9);
}

/// Collinear cases scale onto one dimension at their signed distances from the centre.
#[test]
fn mds_recovers_a_line() {
    let found = classical_scaling(&[&[0.0, 1.0, 2.0, 3.0][..], &[0.0, 2.0, 4.0, 6.0][..]]);
    assert_eq!(found.coordinates[0].len(), 1);
    assert_close(found.coordinates[0][0].abs(), 3.3541019662496847, 1e-9);
    assert_close(found.coordinates[1][0].abs(), 1.118033988749895, 1e-9);
}

/// The percentile by linear interpolation between the closest ranks.
#[test]
fn percentile_interpolates() {
    assert_close(percentile(&[1.0, 2.0, 3.0, 4.0], 95.0), 3.85, 1e-12);
    assert_close(percentile(&[4.0, 1.0, 3.0, 2.0], 50.0), 2.5, 1e-12);
    assert!(percentile(&[], 95.0).is_nan());
}

/// Parallel analysis on USArrests: data eigenvalues are the PCA ones, the simulated
/// means sum to the number of variables, and seeded runs agree exactly.
#[test]
fn parallel_analysis_usarrests() {
    let data = usarrests();
    let request = variables_request(PARALLEL, &VARIABLES).with_option("replicates", 40);
    let result = run(&data, &request);
    let eigenvalues = table(&result, "eigenvalues");
    assert_close(
        numbers(eigenvalues, "eigenvalue")[0],
        2.480241579149493,
        1e-9,
    );
    let means = numbers(eigenvalues, "random_mean");
    assert_close(means.iter().sum::<f64>(), 4.0, 1e-9);
    assert!(means[0] > 1.0 && means[0] < 2.0);
    let limits = numbers(eigenvalues, "random_limit");
    assert!(limits[0] > means[0] && limits[0] < 3.0);
    assert!(numbers(eigenvalues, "difference")[0] > 0.0);
    let again = run(&data, &request);
    assert_eq!(
        numbers(table(&again, "eigenvalues"), "random_mean"),
        means
    );
}

/// Requests that cannot form the analyses are validation errors.
#[test]
fn new_methods_validation() {
    let data = usarrests();
    assert!(!issues(&data, &variables_request(MDS, &["Murder"])).is_empty());
    assert!(!issues(&data, &variables_request(PARALLEL, &["Murder"])).is_empty());
    assert!(
        !issues(&data, &cca_request(&["Murder"], &["Murder"])).is_empty()
    );
    assert!(
        !issues(&data, &cca_request(&["Murder", "Murder"], &["Rape"])).is_empty()
    );
    let same = MethodRequest::new(CORRESPONDENCE, "ds-1")
        .with_role("row", &["Murder"])
        .with_role("column", &["Murder"]);
    assert!(!issues(&data, &same).is_empty());
}
