//! The 11 linear regression problems of the NIST Statistical Reference Datasets.
//!
//! <https://www.itl.nist.gov/div898/strd/lls/lls.shtml>, data in the public domain.

use serde_json::Value;
use stat_linalg::Matrix;
use stat_model::{LinearModel, PolynomialFit};

use crate::{assert_close, standard_errors};

/// Digits of the project contract for deterministic results.
const TOLERANCE: f64 = 1e-10;

struct Dataset {
    certified: Vec<f64>,
    standard_errors: Vec<f64>,
    residual_sum_of_squares: f64,
    residual_standard_deviation: f64,
    r_squared: f64,
    y: Vec<f64>,
    /// One row per observation.
    x: Vec<Vec<f64>>,
}

impl Dataset {
    fn read(name: &str) -> Self {
        let json: Value = serde_json::from_str(include_str!("../nist.json")).unwrap();
        let json = &json["datasets"][name];
        let number = |text: &str| -> f64 { text.parse().unwrap() };
        let table = |key: &str| -> Vec<Vec<f64>> {
            (json[key].as_array().unwrap().iter())
                .map(|line| line.as_str().unwrap().split(' ').map(number).collect())
                .collect()
        };
        let parameters = table("parameters");
        let rows = table("rows");
        let single = |key: &str| number(json[key].as_str().unwrap());
        Self {
            certified: parameters.iter().map(|p| p[0]).collect(),
            standard_errors: parameters.iter().map(|p| p[1]).collect(),
            residual_sum_of_squares: single("residual_sum_of_squares"),
            residual_standard_deviation: single("residual_standard_deviation"),
            r_squared: single("r_squared"),
            y: rows.iter().map(|row| row[0]).collect(),
            x: rows.iter().map(|row| row[1..].to_vec()).collect(),
        }
    }

    /// Checks everything NIST certifies.
    fn check(&self, coefficients: &[f64], covariance: &Matrix, model: &LinearModel, centred: bool) {
        assert_eq!(model.rank(), self.certified.len());
        assert_close(coefficients, &self.certified, TOLERANCE);
        let residual = model.residual_sum_of_squares();
        let total = model.total_sum_of_squares(centred);
        assert_close(&[1.0 - residual / total], &[self.r_squared], TOLERANCE);
        if self.residual_sum_of_squares == 0.0 {
            // An exact fit: what remains is rounding of the response.
            assert!(residual <= 1e-28 * total, "{residual}");
            return;
        }
        assert_close(
            &standard_errors(covariance),
            &self.standard_errors,
            TOLERANCE,
        );
        assert_close(&[residual], &[self.residual_sum_of_squares], TOLERANCE);
        let deviation = model.variance().unwrap().sqrt();
        assert_close(&[deviation], &[self.residual_standard_deviation], TOLERANCE);
    }

    fn check_powers(&self) {
        let x = Matrix::from_fn(self.y.len(), self.certified.len(), |i, j| {
            self.x[i][0].powi(j as i32)
        });
        let model = LinearModel::ordinary(&x, &self.y).unwrap();
        self.check(
            model.coefficients(),
            &model.covariance().unwrap(),
            &model,
            true,
        );
    }

    fn check_polynomial(&self) {
        let x: Vec<f64> = self.x.iter().map(|row| row[0]).collect();
        let fit = PolynomialFit::new(&x, &self.y, self.certified.len() - 1, None).unwrap();
        let model = fit.model();
        let covariance = fit.covariance(&model.covariance().unwrap()).unwrap();
        self.check(fit.coefficients(), &covariance, model, true);
    }
}

#[test]
fn norris() {
    Dataset::read("Norris").check_powers();
    Dataset::read("Norris").check_polynomial();
}

#[test]
fn pontius() {
    Dataset::read("Pontius").check_powers();
    Dataset::read("Pontius").check_polynomial();
}

#[test]
fn without_a_constant() {
    for name in ["NoInt1", "NoInt2"] {
        let data = Dataset::read(name);
        let x = Matrix::from_fn(data.y.len(), 1, |i, _| data.x[i][0]);
        let model = LinearModel::ordinary(&x, &data.y).unwrap();
        data.check(
            model.coefficients(),
            &model.covariance().unwrap(),
            &model,
            false,
        );
    }
}

#[test]
fn longley() {
    let data = Dataset::read("Longley");
    let x = Matrix::from_fn(16, 7, |i, j| if j == 0 { 1.0 } else { data.x[i][j - 1] });
    let model = LinearModel::ordinary(&x, &data.y).unwrap();
    data.check(
        model.coefficients(),
        &model.covariance().unwrap(),
        &model,
        true,
    );
}

/// The most difficult problem: a polynomial of degree 10 far from its natural centre.
#[test]
fn filip() {
    Dataset::read("Filip").check_polynomial();
}

#[test]
fn wampler() {
    for name in ["Wampler1", "Wampler2", "Wampler3", "Wampler4", "Wampler5"] {
        Dataset::read(name).check_powers();
        Dataset::read(name).check_polynomial();
    }
}
