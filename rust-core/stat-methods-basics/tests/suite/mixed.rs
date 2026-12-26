//! Tests for the linear mixed model (C-115): printed lme4 values on
//! sleepstudy, a balanced one-way closed form, a boundary fit, and
//! undefined-fit cases.

use stat_contract::{MethodRequest, MethodResult};
use stat_data::testing::DatasetBuilder;

use crate::{assert_printed, dataset, issues, numbers, run, table};

const LMM_URI: &str = "general.mixed.lmm";

fn cell(result: &MethodResult, table_id: &str, key: &str, row: usize) -> f64 {
    numbers(table(result, table_id), key)[row]
}

fn close(actual: f64, expected: f64, tolerance: f64) -> bool {
    (actual - expected).abs() <= tolerance
}

/// sleepstudy reaction times (Bates et al. 2015): 18 subjects, days 0..9.
const REACTION: [f64; 180] = [
    249.56, 258.7047, 250.8006, 321.4398, 356.8519, 414.6901, 382.2038, 290.1486, 430.5853,
    466.3535, 222.7339, 205.2658, 202.9778, 204.707, 207.7161, 215.9618, 213.6303, 217.7272,
    224.2957, 237.3142, 199.0539, 194.3322, 234.32, 232.8416, 229.3074, 220.4579, 235.4208,
    255.7511, 261.0125, 247.5153, 321.5426, 300.4002, 283.8565, 285.133, 285.7973, 297.5855,
    280.2396, 318.2613, 305.3495, 354.0487, 287.6079, 285.0, 301.8206, 320.1153, 316.2773,
    293.3187, 290.075, 334.8177, 293.7469, 371.5811, 234.8606, 242.8118, 272.9613, 309.7688,
    317.4629, 309.9976, 454.1619, 346.8311, 330.3003, 253.8644, 283.8424, 289.555, 276.7693,
    299.8097, 297.171, 338.1665, 332.0265, 348.8399, 333.36, 362.0428, 265.4731, 276.2012,
    243.3647, 254.6723, 279.0244, 284.1912, 305.5248, 331.5229, 335.7469, 377.299, 241.6083,
    273.9472, 254.4907, 270.8021, 251.4519, 254.6362, 245.4523, 235.311, 235.7541, 237.2466,
    312.3666, 313.8058, 291.6112, 346.1222, 365.7324, 391.8385, 404.2601, 416.6923, 455.8643,
    458.9167, 236.1032, 230.3167, 238.9256, 254.922, 250.7103, 269.7744, 281.5648, 308.102,
    336.2806, 351.6451, 256.2968, 243.4543, 256.2046, 255.5271, 268.9165, 329.7247, 379.4445,
    362.9184, 394.4872, 389.0527, 250.5265, 300.0576, 269.8939, 280.5891, 271.8274, 304.6336,
    287.7466, 266.5955, 321.5418, 347.5655, 221.6771, 298.1939, 326.8785, 346.8555, 348.7402,
    352.8287, 354.4266, 360.4326, 375.6406, 388.5417, 271.9235, 268.4369, 257.2424, 277.6566,
    314.8222, 317.2135, 298.1353, 348.1229, 340.28, 366.5131, 225.264, 234.5235, 238.9008, 240.473,
    267.5373, 344.1937, 281.1481, 347.5855, 365.163, 372.2288, 269.8804, 272.4428, 277.8989,
    281.7895, 279.1705, 284.512, 259.2658, 304.6306, 350.7807, 369.4692, 269.4117, 273.474,
    297.5968, 310.6316, 287.1726, 329.6076, 334.4818, 343.2199, 369.1417, 364.1236,
];

fn sleepstudy_data() -> stat_data::Dataset {
    let days: Vec<f64> = (0..180).map(|i| (i % 10) as f64).collect();
    let subject: Vec<f64> = (0..180).map(|i| (i / 10 + 1) as f64).collect();
    dataset(
        DatasetBuilder::new()
            .numeric("reaction", &REACTION)
            .numeric("days", &days)
            .numeric("subject", &subject),
    )
}

fn sleepstudy_request(slope: bool) -> MethodRequest {
    let mut request = MethodRequest::new(LMM_URI, "ds-1")
        .with_role("response", &["reaction"])
        .with_role("predictors", &["days"])
        .with_role("grouping", &["subject"]);
    if slope {
        request = request.with_role("random_slope", &["days"]);
    }
    request
}

#[test]
fn lmm_sleepstudy_random_intercept_printed() {
    let output = run(&sleepstudy_data(), &sleepstudy_request(false));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert_eq!(estimates.len(), 2);
    assert_printed(estimates[0], "251.4051");
    assert_printed(estimates[1], "10.4673");
    assert_printed(errors[0], "9.7467");
    assert_printed(errors[1], "0.8042");
    assert_printed(cell(&output, "summary", "criterion", 0), "1786.465");
    let variances = numbers(table(&output, "variance_components"), "variance");
    assert_printed(variances[0], "1378.2");
    assert_printed(variances[1], "960.5");
    assert!(close(
        cell(&output, "summary", "criterion", 0),
        1786.4650853949208,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -897.0552968361865,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "sigma", 0),
        30.991233835317836,
        1e-4
    ));
    assert!(
        close(variances[0], 1378.178571259423, 1e-3),
        "{variances:?}"
    );
    assert_eq!(cell(&output, "summary", "n", 0), 180.0);
    assert_eq!(cell(&output, "summary", "n_groups", 0), 18.0);
    let blups = numbers(table(&output, "random_effects"), "intercept");
    assert_eq!(blups.len(), 18);
    assert!(close(blups[0], 40.7837099612503, 1e-3), "{blups:?}");
    assert!(close(blups[17], 18.115746776792864, 1e-3));
    let correlations = numbers(table(&output, "variance_components"), "correlation");
    assert!(correlations.iter().all(|v| v.is_nan()), "{correlations:?}");
}

#[test]
fn lmm_sleepstudy_random_slope_printed() {
    let output = run(&sleepstudy_data(), &sleepstudy_request(true));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert_printed(estimates[0], "251.405");
    assert_printed(estimates[1], "10.467");
    assert_printed(errors[0], "6.825");
    assert_printed(errors[1], "1.546");
    assert_printed(cell(&output, "summary", "criterion", 0), "1743.628");
    let variances = numbers(table(&output, "variance_components"), "variance");
    assert_eq!(variances.len(), 3);
    assert_printed(variances[0], "612.09");
    assert_printed(variances[1], "35.07");
    assert_printed(variances[2], "654.94");
    assert!(close(
        cell(&output, "variance_components", "correlation", 1),
        0.06555131504294338,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "criterion", 0),
        1743.6282719584904,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -875.9985236921315,
        1e-3
    ));
    assert!(close(
        cell(&output, "summary", "sigma", 0),
        25.59181559224186,
        1e-4
    ));
    assert!(
        close(variances[0], 612.0899742602982, 1e-3),
        "{variances:?}"
    );
    assert!(close(variances[1], 35.07165971331448, 1e-3));
    let intercepts = numbers(table(&output, "random_effects"), "intercept");
    let slopes = numbers(table(&output, "random_effects"), "slope");
    assert_eq!(intercepts.len(), 18);
    assert!(
        close(intercepts[0], 2.2585656376483882, 1e-3),
        "{intercepts:?}"
    );
    assert!(close(slopes[0], 9.19897185555098, 1e-3), "{slopes:?}");
    assert!(close(intercepts[17], 12.314540577981514, 1e-3));
    assert!(close(slopes[17], 1.2840295540533273, 1e-3));
}

#[test]
fn lmm_sleepstudy_ml_method() {
    let request = sleepstudy_request(false).with_option("method", "ml");
    let output = run(&sleepstudy_data(), &request);
    let variances = numbers(table(&output, "variance_components"), "variance");
    assert!(close(
        cell(&output, "summary", "criterion", 0),
        1794.0786430052256,
        1e-3
    ));
    assert!(
        close(variances[0], 1296.8702211593993, 1e-3),
        "{variances:?}"
    );
    assert!(close(
        cell(&output, "summary", "loglik", 0),
        -897.0393215026129,
        1e-3
    ));
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(
        close(estimates[0], 251.40510484848488, 1e-6),
        "{estimates:?}"
    );
    assert!(close(estimates[1], 10.467285959595955, 1e-6));
}

/// Balanced three-group fixture with a within-group index predictor.
fn balanced_data() -> stat_data::Dataset {
    dataset(
        DatasetBuilder::new()
            .numeric(
                "x",
                &[0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0],
            )
            .numeric(
                "y",
                &[
                    10.0, 12.0, 11.0, 13.0, 20.0, 22.0, 21.0, 23.0, 15.0, 17.0, 16.0, 18.0,
                ],
            )
            .numeric(
                "g",
                &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0],
            ),
    )
}

fn balanced_request() -> MethodRequest {
    MethodRequest::new(LMM_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x"])
        .with_role("grouping", &["g"])
}

#[test]
fn lmm_balanced_fixture_values() {
    let output = run(&balanced_data(), &balanced_request());
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    let errors = numbers(table(&output, "coefficients"), "se");
    assert!(close(estimates[0], 15.3, 1e-6), "{estimates:?}");
    assert!(close(estimates[1], 0.8, 1e-6));
    assert!(close(errors[0], 2.90423527, 1e-5), "{errors:?}");
    assert!(close(errors[1], 0.21213204, 1e-5));
    let variances = numbers(table(&output, "variance_components"), "variance");
    assert!(
        close(variances[0], 24.831247484076595, 1e-4),
        "{variances:?}"
    );
    assert!(close(variances[1], 0.675, 1e-4));
    assert!(close(
        cell(&output, "summary", "criterion", 0),
        39.637727182082955,
        1e-3
    ));
    let blups = numbers(table(&output, "random_effects"), "intercept");
    assert!(close(blups[0], -4.966249995761511, 1e-4), "{blups:?}");
    assert!(close(blups[1], 4.966249995761525, 1e-4));
    assert!(close(blups[2], 0.0, 1e-4));
}

#[test]
fn lmm_boundary_zero_group_variance() {
    // Equal group means: the REML optimum sits at a zero group variance.
    let data = dataset(
        DatasetBuilder::new()
            .numeric(
                "x",
                &[0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0],
            )
            .numeric(
                "y",
                &[
                    12.0, 18.0, 10.0, 20.0, 14.0, 16.0, 12.0, 18.0, 16.0, 14.0, 18.0, 12.0,
                ],
            )
            .numeric(
                "g",
                &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0],
            ),
    );
    let output = run(&data, &balanced_request());
    let variances = numbers(table(&output, "variance_components"), "variance");
    assert!(close(variances[0], 0.0, 1e-6), "{variances:?}");
    assert!(close(variances[1], 10.373333333333333, 1e-4));
    assert!(close(
        cell(&output, "summary", "criterion", 0),
        56.96411162140448,
        1e-3
    ));
    let blups = numbers(table(&output, "random_effects"), "intercept");
    assert!(blups.iter().all(|&b| b.abs() <= 1e-6), "{blups:?}");
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(close(estimates[0], 14.2, 1e-6), "{estimates:?}");
    assert!(close(estimates[1], 0.5333333333333333, 1e-6));
}

#[test]
fn lmm_no_intercept_fits() {
    let request = sleepstudy_request(false).with_option("intercept", false);
    let output = run(&sleepstudy_data(), &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert_eq!(estimates.len(), 1);
    assert!(estimates[0].is_finite(), "{estimates:?}");
    let blups = numbers(table(&output, "random_effects"), "intercept");
    assert_eq!(blups.len(), 18);
}

#[test]
fn lmm_singular_design_is_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric("x1", &[0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0])
            .numeric("x2", &[0.0, 2.0, 4.0, 6.0, 0.0, 2.0, 4.0, 6.0])
            .numeric("y", &[10.0, 12.0, 11.0, 13.0, 20.0, 22.0, 21.0, 23.0])
            .numeric("g", &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0]),
    );
    let request = MethodRequest::new(LMM_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x1", "x2"])
        .with_role("grouping", &["g"]);
    let output = run(&data, &request);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_nan()), "{estimates:?}");
    assert_eq!(cell(&output, "cases", "n", 0), 8.0);
}

#[test]
fn lmm_weighted_cases_are_undefined() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric(
                "x",
                &[0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0],
            )
            .numeric(
                "y",
                &[
                    10.0, 12.0, 11.0, 13.0, 20.0, 22.0, 21.0, 23.0, 15.0, 17.0, 16.0, 18.0,
                ],
            )
            .numeric(
                "g",
                &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, 2.0, 2.0, 3.0, 3.0, 3.0, 3.0],
            )
            .numeric(
                "w",
                &[2.0, 1.0, 1.0, 1.0, 1.0, 3.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            )
            .weight("w"),
    );
    let output = run(&data, &balanced_request());
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(estimates.iter().all(|v| v.is_nan()), "{estimates:?}");
}

#[test]
fn lmm_missing_cases_are_excluded() {
    let data = dataset(
        DatasetBuilder::new()
            .numeric(
                "x",
                &[
                    0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 0.0, 1.0, 2.0, 3.0, 1.0, 1.0,
                ],
            )
            .numeric(
                "y",
                &[
                    10.0,
                    12.0,
                    11.0,
                    13.0,
                    20.0,
                    22.0,
                    21.0,
                    23.0,
                    15.0,
                    17.0,
                    16.0,
                    18.0,
                    f64::NAN,
                    9.0,
                ],
            )
            .numeric(
                "g",
                &[
                    1.0,
                    1.0,
                    1.0,
                    1.0,
                    2.0,
                    2.0,
                    2.0,
                    2.0,
                    3.0,
                    3.0,
                    3.0,
                    3.0,
                    1.0,
                    f64::NAN,
                ],
            ),
    );
    let output = run(&data, &balanced_request());
    assert_eq!(cell(&output, "cases", "n", 0), 12.0);
    assert_eq!(cell(&output, "cases", "missing", 0), 2.0);
    let estimates = numbers(table(&output, "coefficients"), "estimate");
    assert!(close(estimates[0], 15.3, 1e-6), "{estimates:?}");
}

#[test]
fn validation_reports_request_problems() {
    let data = balanced_data();
    let good = balanced_request();
    assert!(issues(&data, &good).is_empty());
    let no_grouping = MethodRequest::new(LMM_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("predictors", &["x"]);
    assert!(!issues(&data, &no_grouping).is_empty());
    let slope_not_predictor = balanced_request().with_role("random_slope", &["g"]);
    assert!(!issues(&data, &slope_not_predictor).is_empty());
    let no_predictors = MethodRequest::new(LMM_URI, "ds-1")
        .with_role("response", &["y"])
        .with_role("grouping", &["g"]);
    assert!(!issues(&data, &no_predictors).is_empty());
    let no_response = MethodRequest::new(LMM_URI, "ds-1")
        .with_role("predictors", &["x"])
        .with_role("grouping", &["g"]);
    assert!(!issues(&data, &no_response).is_empty());
}
