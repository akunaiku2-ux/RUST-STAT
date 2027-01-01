use stat_contract::MethodRequest;
use stat_data::testing::DatasetBuilder;
use stat_methods_basics::effect_size::{
    cohess_d, eta_squared, hedges_g, omega_squared, partial_eta_squared,
};
use stat_methods_basics::means::{Group, pooled};
use stat_methods_basics::sample::Sample;
use stat_methods_basics::variation::one_way;

use crate::{assert_close, dataset, numbers, run, table};

const COHENS_D: &str = "general.effect_size.cohens_d";
const HEDGES_G: &str = "general.effect_size.hedges_g";
const ETA_SQUARED: &str = "general.effect_size.eta_squared";
const PARTIAL_ETA_SQUARED: &str = "general.effect_size.partial_eta_squared";
const OMEGA_SQUARED: &str = "general.effect_size.omega_squared";

/// The groups of the t-test suite as summaries.
fn summary(values: &[f64]) -> Group {
    let moments = Sample::new(values.to_vec(), None).moments();
    Group {
        n: moments.n,
        mean: moments.mean,
        variance: moments.variance,
    }
}

fn grouped(groups: &[&[f64]]) -> DatasetBuilder {
    let values: Vec<f64> = groups.iter().flat_map(|g| g.iter().copied()).collect();
    let codes: Vec<f64> = groups
        .iter()
        .enumerate()
        .flat_map(|(i, g)| std::iter::repeat_n(f64::from(i as u32), g.len()))
        .collect();
    DatasetBuilder::new()
        .numeric("x", &values)
        .numeric("g", &codes)
}

fn request(id: &str) -> MethodRequest {
    MethodRequest::new(id, "ds-1")
        .with_role("variables", &["x"])
        .with_role("group", &["g"])
}

/// Absolute-or-relative closeness for the printed literals below.
fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-9 * (1.0 + expected.abs()),
        "{actual} instead of {expected}"
    );
}

const A: [f64; 6] = [1.0, 2.0, 4.0, 8.0, 16.0, 3.0];
const B: [f64; 5] = [2.0, 3.0, 5.0, 9.0, 4.0];

/// Cohen's d and Hedges' g on the t-test suite groups, core and through the run.
/// The literals are the SciPy 1.17 nct-inversion values of `docs/literature/effect-size.md`.
#[test]
fn d_and_g_anchors() {
    let (a, b) = (summary(&A), summary(&B));
    let d = cohess_d(a, b, 0.05);
    near(d.value, 0.23429971092375784);
    near(d.lower, -0.9636534252797104);
    near(d.upper, 1.4195449828940125);
    near(d.unit, 4.552573549754679);

    let g = hedges_g(a, b, 0.05);
    near(g.value, 0.21412062296747553);
    near(g.lower, -0.880658669753018);
    near(g.upper, 1.2972865176369266);
    near(g.value / d.value, 0.9138748917925524);

    let result = run(&dataset(grouped(&[&A, &B])), &request(COHENS_D));
    let rows = table(&result, "effect");
    assert_eq!(rows.rows.len(), 1);
    near(numbers(rows, "d")[0], 0.23429971092375784);
    near(numbers(rows, "ci_lower")[0], -0.9636534252797104);
    near(numbers(rows, "ci_upper")[0], 1.4195449828940125);
    near(numbers(rows, "sd")[0], 4.552573549754679);
    near(numbers(rows, "df")[0], 9.0);

    let result = run(&dataset(grouped(&[&A, &B])), &request(HEDGES_G));
    near(
        numbers(table(&result, "effect"), "g")[0],
        0.21412062296747553,
    );
}

/// On the NIST groups 1 and 2, d is large and its interval excludes zero.
#[test]
fn d_on_nist_groups() {
    let g1 = summary(&[6.9, 5.4, 5.8, 4.6, 4.0]);
    let g2 = summary(&[8.3, 6.8, 7.8, 9.2, 6.5]);
    let d = cohess_d(g1, g2, 0.05);
    near(d.value, -2.143796181768574);
    near(d.lower, -3.718814984128073);
    near(d.upper, -0.4926873819779575);
    let g = hedges_g(g1, g2, 0.05);
    near(g.value, -1.9352119600052506);
    near(g.lower, -3.3569866834981967);
    near(g.upper, -0.444750542171805);
}

/// With two groups eta squared is t^2/(t^2+df) of the pooled test, and omega squared is the
/// adjusted proportion of the same layout.
#[test]
fn two_groups_eta_identity() {
    let parts: [(&[f64], Option<&[f64]>); 2] = [(&A, None), (&B, None)];
    let layout = one_way(&parts);
    let eta = eta_squared(&layout, 0.05);
    let (a, b) = (summary(&A), summary(&B));
    let contrast = pooled(a, b);
    let t = contrast.difference / contrast.se;
    near(eta.value, t * t / (t * t + contrast.df));
    assert_close(eta.value, partial_eta_squared(&layout, 0.05).value, 1e-15);
    let mse = layout.within / layout.df2;
    let classic = (layout.between - layout.df1 * mse) / (layout.between + layout.within + mse);
    near(omega_squared(&layout, 0.05).value, classic);
    assert!(eta.lower >= 0.0 && eta.lower <= eta.value && eta.value <= eta.upper);
}

/// The NIST four groups and ToothGrowth by dose, core and through the run.
/// The literals are the SciPy 1.17 ncf-inversion values of `docs/literature/effect-size.md`.
#[test]
fn nist_and_toothgrowth_proportions() {
    let nist: [&[f64]; 4] = [
        &[6.9, 5.4, 5.8, 4.6, 4.0],
        &[8.3, 6.8, 7.8, 9.2, 6.5],
        &[8.0, 10.5, 8.1, 6.9, 9.3],
        &[5.8, 3.8, 6.1, 5.6, 6.2],
    ];
    let parts: Vec<(&[f64], Option<&[f64]>)> = nist.iter().map(|g| (*g, None)).collect();
    let layout = one_way(&parts);
    let eta = eta_squared(&layout, 0.05);
    near(eta.value, 0.6457945169017832);
    near(eta.lower, 0.2136139341511512);
    near(eta.upper, 0.7580951076217496);
    near(omega_squared(&layout, 0.05).value, 0.5668325392336767);
    near(omega_squared(&layout, 0.05).lower, eta.lower);
    near(omega_squared(&layout, 0.05).upper, eta.upper);

    let result = run(&dataset(grouped(&nist)), &request(ETA_SQUARED));
    let rows = table(&result, "effect");
    near(numbers(rows, "eta_squared")[0], 0.6457945169017832);
    near(numbers(rows, "ci_lower")[0], 0.2136139341511512);
    near(numbers(rows, "ci_upper")[0], 0.7580951076217496);
    near(numbers(rows, "df1")[0], 3.0);
    near(numbers(rows, "df2")[0], 16.0);

    let result = run(&dataset(grouped(&nist)), &request(PARTIAL_ETA_SQUARED));
    near(
        numbers(table(&result, "effect"), "partial_eta_squared")[0],
        0.6457945169017832,
    );
    let result = run(&dataset(grouped(&nist)), &request(OMEGA_SQUARED));
    near(
        numbers(table(&result, "effect"), "omega_squared")[0],
        0.5668325392336767,
    );

    let vc: [[f64; 10]; 3] = [
        [4.2, 11.5, 7.3, 5.8, 6.4, 10.0, 11.2, 11.2, 5.2, 7.0],
        [16.5, 16.5, 15.2, 17.3, 22.5, 17.3, 13.6, 14.5, 18.8, 15.5],
        [23.6, 18.5, 33.9, 25.5, 26.4, 32.5, 26.7, 21.5, 23.3, 29.5],
    ];
    let oj: [[f64; 10]; 3] = [
        [15.2, 21.5, 17.6, 9.7, 14.5, 10.0, 8.2, 9.4, 16.5, 9.7],
        [19.7, 23.3, 23.6, 26.4, 20.0, 25.2, 25.8, 21.2, 14.5, 27.3],
        [25.5, 26.4, 22.4, 24.5, 24.8, 30.9, 26.4, 27.3, 29.4, 23.0],
    ];
    let joined: Vec<Vec<f64>> = (0..3)
        .map(|i| [vc[i].as_slice(), oj[i].as_slice()].concat())
        .collect();
    let refs: Vec<&[f64]> = joined.iter().map(|g| g.as_slice()).collect();
    let result = run(&dataset(grouped(&refs)), &request(ETA_SQUARED));
    let rows = table(&result, "effect");
    near(numbers(rows, "eta_squared")[0], 0.702864194793904);
    near(numbers(rows, "ci_lower")[0], 0.554486619324958);
    near(numbers(rows, "ci_upper")[0], 0.7766151812571179);
    let result = run(&dataset(grouped(&refs)), &request(OMEGA_SQUARED));
    near(
        numbers(table(&result, "effect"), "omega_squared")[0],
        0.6888474779441616,
    );
}

/// A change of scale and origin does not move d, g or the proportions.
#[test]
fn affine_invariance() {
    let moved = |values: &[f64]| -> Vec<f64> { values.iter().map(|x| 3.0 * x + 7.0).collect() };
    let (am, bm) = (moved(&A), moved(&B));
    near(
        cohess_d(summary(&am), summary(&bm), 0.05).value,
        cohess_d(summary(&A), summary(&B), 0.05).value,
    );
    near(
        hedges_g(summary(&am), summary(&bm), 0.05).value,
        hedges_g(summary(&A), summary(&B), 0.05).value,
    );
    let parts: [(&[f64], Option<&[f64]>); 2] = [(&am, None), (&bm, None)];
    let parts_plain: [(&[f64], Option<&[f64]>); 2] = [(&A, None), (&B, None)];
    near(
        eta_squared(&one_way(&parts), 0.05).value,
        eta_squared(&one_way(&parts_plain), 0.05).value,
    );
}

/// Sets that cannot carry the estimate are undefined with a reason; degrees of freedom stay.
#[test]
fn undefined_sets() {
    // Three groups for d and g.
    for id in [COHENS_D, HEDGES_G] {
        let result = run(&dataset(grouped(&[&A, &B, &A])), &request(id));
        let rows = table(&result, "effect");
        assert_eq!(rows.rows.len(), 1, "{id}");
        assert!(
            numbers(rows, if id == COHENS_D { "d" } else { "g" })[0].is_nan(),
            "{id}"
        );
    }
    // One group for the proportions.
    for id in [ETA_SQUARED, PARTIAL_ETA_SQUARED, OMEGA_SQUARED] {
        let result = run(&dataset(grouped(&[&A])), &request(id));
        let rows = table(&result, "effect");
        assert_eq!(rows.rows.len(), 1, "{id}");
        let key = match id {
            ETA_SQUARED => "eta_squared",
            PARTIAL_ETA_SQUARED => "partial_eta_squared",
            _ => "omega_squared",
        };
        assert!(numbers(rows, key)[0].is_nan(), "{id}");
    }
    // No variation within the groups: d and eta squared are undefined, df2 is not.
    let flat: [&[f64]; 2] = [&[1.0, 1.0, 1.0], &[2.0, 2.0, 2.0]];
    let result = run(&dataset(grouped(&flat)), &request(COHENS_D));
    let rows = table(&result, "effect");
    assert!(numbers(rows, "d")[0].is_nan());
    near(numbers(rows, "df")[0], 4.0);
    let result = run(&dataset(grouped(&flat)), &request(ETA_SQUARED));
    let rows = table(&result, "effect");
    assert!(numbers(rows, "eta_squared")[0].is_nan());
    near(numbers(rows, "df2")[0], 4.0);
    // No variation at all.
    let tied: [&[f64]; 2] = [&[1.0, 1.0], &[1.0, 1.0]];
    let result = run(&dataset(grouped(&tied)), &request(OMEGA_SQUARED));
    assert!(numbers(table(&result, "effect"), "omega_squared")[0].is_nan());
}
