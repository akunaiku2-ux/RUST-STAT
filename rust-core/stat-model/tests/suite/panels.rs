//! Robust standard errors printed by Stata and R for two public domain data sets.
//!
//! The values are the ones stored in the test suite of statsmodels; `docs/literature/linear-model.md`
//! names the commands. Stata kept the panel data in single precision, which shows in its results
//! from the eighth digit on, so the data are rounded in the same way here.

use serde_json::Value;
use stat_linalg::Matrix;
use stat_math::summation;
use stat_model::{ClusterCorrection, Hac, HcCorrection, LinearModel, RobustCovariance, Wald, wald};

use crate::{assert_close, standard_errors};

/// The printed values have 13 or 14 digits.
const STATA: f64 = 1e-11;
/// The values from R have 10 digits.
const R: f64 = 1e-9;

fn rows(set: &str) -> Vec<Vec<f64>> {
    let json: Value = serde_json::from_str(include_str!("../panels.json")).unwrap();
    (json[set]["rows"].as_array().unwrap().iter())
        .map(|line| {
            (line.as_str().unwrap().split(' '))
                .map(|number| number.parse().unwrap())
                .collect()
        })
        .collect()
}

/// Growth of investment on growth of output and the lagged interest rate.
fn macro_model() -> LinearModel {
    let rows = rows("macro");
    let growth = |j: usize, i: usize| 400.0 * (libm::log(rows[i + 1][j]) - libm::log(rows[i][j]));
    let n = rows.len() - 1;
    let x = Matrix::from_fn(n, 3, |i, j| match j {
        0 => growth(0, i),
        1 => rows[i][2],
        _ => 1.0,
    });
    let y: Vec<f64> = (0..n).map(|i| growth(1, i)).collect();
    LinearModel::ordinary(&x, &y).unwrap()
}

struct Panel {
    x: Matrix,
    y: Vec<f64>,
    firms: Vec<usize>,
    years: Vec<usize>,
    times: Vec<i64>,
}

fn grunfeld() -> Panel {
    let rows = rows("grunfeld");
    let single = |value: f64| f64::from(value as f32);
    Panel {
        x: Matrix::from_fn(rows.len(), 3, |i, j| {
            if j == 2 { 1.0 } else { single(rows[i][j + 1]) }
        }),
        y: rows.iter().map(|row| single(row[0])).collect(),
        firms: rows.iter().map(|row| row[3] as usize).collect(),
        years: rows.iter().map(|row| row[4] as usize).collect(),
        times: rows.iter().map(|row| row[4] as i64).collect(),
    }
}

/// Joint test of the two slopes.
fn slopes(model: &LinearModel, covariance: &Matrix) -> Wald {
    let restrictions = Matrix::from_fn(2, 3, |i, j| f64::from(u8::from(i == j)));
    wald(model.coefficients(), covariance, &restrictions, &[0.0; 2]).unwrap()
}

#[track_caller]
fn check(model: &LinearModel, robust: &RobustCovariance, errors: [f64; 3], f: Option<f64>) {
    assert_eq!((robust.saturated, robust.truncated), (0, false));
    assert_close(&standard_errors(&robust.matrix), &errors, STATA);
    if let Some(f) = f {
        let test = slopes(model, &robust.matrix);
        assert_close(&[test.chi_squared / test.hypotheses as f64], &[f], STATA);
    }
}

#[test]
fn macro_data_heteroskedastic() {
    let model = macro_model();
    let expected = [4.3742216647032, -0.61399696947899, -9.4816727746549];
    assert_close(model.coefficients(), &expected, STATA);
    let sandwich = model.sandwich().unwrap();
    // regress, vce(robust)
    let errors = [0.32355452428856, 0.32772840315987, 1.3690593206013];
    let robust = sandwich.heteroskedastic(HcCorrection::Hc1).unwrap();
    check(&model, &robust, errors, Some(92.94502024547633));
    // ivreg2, robust
    let errors = [0.32114290415293, 0.32528567293437, 1.3588550094989];
    let robust = sandwich.heteroskedastic(HcCorrection::Hc0).unwrap();
    check(&model, &robust, errors, None);
}

#[test]
fn macro_data_newey_west() {
    let model = macro_model();
    let sandwich = model.sandwich().unwrap();
    let time: Vec<i64> = (0..202).collect();
    // newey, lag(4)
    let mut hac = Hac::newey_west(4);
    let errors = [0.33125644884286, 0.29582347593197, 1.1859338087713];
    let robust = sandwich.autocorrelated(&time, None, &hac).unwrap();
    check(&model, &robust, errors, Some(89.45120275471848));
    // ivreg2, robust bw(5)
    hac.small_sample = false;
    let errors = [0.32878742225811, 0.29361854972141, 1.1770944273439];
    let robust = sandwich.autocorrelated(&time, None, &hac).unwrap();
    check(&model, &robust, errors, None);
}

#[test]
fn panel_clustered_by_firm() {
    let panel = grunfeld();
    let model = LinearModel::ordinary(&panel.x, &panel.y).unwrap();
    let expected = [0.11556215606596, 0.23067848754982, -42.714369016733];
    assert_close(model.coefficients(), &expected, STATA);
    let r_squared = 1.0 - model.residual_sum_of_squares() / model.total_sum_of_squares(true);
    assert_close(&[r_squared], &[0.8124080178314147], STATA);

    let sandwich = model.sandwich().unwrap();
    let cluster = |kind| sandwich.clustered(&[&panel.firms], kind).unwrap();
    // regress, vce(cluster firm)
    let errors = [0.01589433647768, 0.08496711097464, 20.425202580078];
    let robust = cluster(ClusterCorrection::Cr1);
    check(&model, &robust, errors, Some(51.59060716590177));
    // ivreg2, cluster(firm)
    let errors = [0.01500272788516, 0.08020079648691, 19.27943055305];
    check(&model, &cluster(ClusterCorrection::Cr0), errors, None);
}

/// R, `summclust` and `sandwich`. R holds the data in double precision.
#[test]
fn panel_cluster_jackknife() {
    let rows = rows("grunfeld");
    let x = Matrix::from_fn(200, 3, |i, j| if j == 2 { 1.0 } else { rows[i][j + 1] });
    let y: Vec<f64> = rows.iter().map(|row| row[0]).collect();
    let firms: Vec<usize> = rows.iter().map(|row| row[3] as usize).collect();
    let model = LinearModel::ordinary(&x, &y).unwrap();
    assert_close(
        model.coefficients(),
        &[0.1155621564, 0.2306784887, -42.71436944],
        R,
    );
    let sandwich = model.sandwich().unwrap();
    let robust = sandwich
        .clustered(&[&firms], ClusterCorrection::Cr3)
        .unwrap();
    let errors = [0.01612997208, 0.1473308781, 34.81338218];
    assert_close(&standard_errors(&robust.matrix), &errors, R);
}

#[test]
fn panel_clustered_by_firm_and_year() {
    let panel = grunfeld();
    let model = LinearModel::ordinary(&panel.x, &panel.y).unwrap();
    let sandwich = model.sandwich().unwrap();
    let cluster = |kind| {
        sandwich
            .clustered(&[&panel.firms, &panel.years], kind)
            .unwrap()
    };
    // ivreg2, cluster(firm year) small
    let errors = [0.01635175387097, 0.07847391274682, 19.505607409785];
    let robust = cluster(ClusterCorrection::Cr1);
    check(&model, &robust, errors, Some(57.99124535923564));
    // ivreg2, cluster(firm year)
    let errors = [0.01543448599542, 0.07407184066336, 18.411420987265];
    check(&model, &cluster(ClusterCorrection::Cr0), errors, None);
}

#[test]
fn panel_autocorrelated() {
    let panel = grunfeld();
    let model = LinearModel::ordinary(&panel.x, &panel.y).unwrap();
    let sandwich = model.sandwich().unwrap();
    // newey, lag(4) force
    let mut hac = Hac::newey_west(4);
    let errors = [0.01142785251475, 0.06842168281423, 16.179042041128];
    let robust = sandwich
        .autocorrelated(&panel.times, Some(&panel.firms), &hac)
        .unwrap();
    check(&model, &robust, errors, Some(73.07593045506036));
    // ivreg2, dkraay(5) small
    let errors = [0.0138548615926, 0.0508450956047, 12.570359466158];
    let robust = sandwich.driscoll_kraay(&panel.times, &hac).unwrap();
    check(&model, &robust, errors, None);
    // xtscc, lag(4)
    hac.small_sample = false;
    let errors = [0.0134360177573, 0.04930800664089, 12.190347184209];
    let robust = sandwich.driscoll_kraay(&panel.times, &hac).unwrap();
    check(&model, &robust, errors, None);
}

#[test]
fn weighted_panel() {
    let panel = grunfeld();
    let weights: Vec<f64> = panel.x.column(0).iter().map(|value| 1.0 / value).collect();
    let model = LinearModel::weighted(&panel.x, &panel.y, &weights).unwrap();
    let expected = [0.11694307068216, 0.10410756769914, -9.2723336171089];
    assert_close(model.coefficients(), &expected, STATA);
    // Residuals are in the units of the response, and the weighted residuals sum to zero.
    let sum = summation::dot(&weights, model.residuals());
    assert!(sum.abs() < 1e-11, "{sum}");

    let sandwich = model.sandwich().unwrap();
    // regress [aw = 1 / value], robust
    let errors = [0.00768545583365, 0.00986959606725, 2.3458404391932];
    let robust = sandwich.heteroskedastic(HcCorrection::Hc1).unwrap();
    check(&model, &robust, errors, Some(158.2726503915062));
    // regress [aw = 1 / value], vce(cluster firm)
    let errors = [0.02609630113434, 0.02285882773869, 5.7204731422962];
    let robust = sandwich
        .clustered(&[&panel.firms], ClusterCorrection::Cr1)
        .unwrap();
    check(&model, &robust, errors, Some(22.90591346432732));
}
