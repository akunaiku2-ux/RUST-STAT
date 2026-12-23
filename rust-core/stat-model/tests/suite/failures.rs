//! Input that cannot be analysed is reported.

use stat_linalg::{LinalgError, Matrix};
use stat_model::{
    ClusterCorrection, Hac, HcCorrection, LinearModel, ModelError, PolynomialFit, Sandwich, wald,
};

fn design(n: usize) -> Matrix {
    Matrix::from_fn(n, 2, |i, j| if j == 0 { 1.0 } else { i as f64 })
}

fn sandwich() -> Sandwich {
    let model = LinearModel::ordinary(&design(5), &[1.0, 3.0, 2.0, 5.0, 4.0]).unwrap();
    model.sandwich().unwrap()
}

#[test]
fn unsuitable_data() {
    let x = design(3);
    let y = [1.0, 2.0, 4.0];
    assert!(matches!(
        LinearModel::ordinary(&x, &y[..2]),
        Err(ModelError::Shape(_))
    ));
    let empty = Matrix::zeros(3, 0);
    assert!(matches!(
        LinearModel::ordinary(&empty, &y),
        Err(ModelError::Shape(_))
    ));
    let result = LinearModel::ordinary(&x, &[1.0, f64::NAN, 2.0]);
    assert!(matches!(
        result,
        Err(ModelError::Linalg(LinalgError::NonFinite { .. }))
    ));
    for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let result = LinearModel::weighted(&x, &y, &[1.0, bad, 1.0]);
        assert_eq!(result.unwrap_err(), ModelError::InvalidWeight { row: 1 });
    }
    let singular = Matrix::from_fn(3, 3, |_, _| 1.0);
    let result = LinearModel::generalised(&x, &y, &singular);
    assert!(matches!(result, Err(ModelError::Linalg(_))));
    assert!(PolynomialFit::new(&[1.0, f64::NAN, 2.0], &y, 1, None).is_err());
}

#[test]
fn no_degrees_of_freedom() {
    let model = LinearModel::ordinary(&design(2), &[1.0, 2.0]).unwrap();
    assert_eq!(
        model.covariance().unwrap_err(),
        ModelError::NoDegreesOfFreedom
    );
    assert_eq!(
        model.sandwich().unwrap_err(),
        ModelError::NoDegreesOfFreedom
    );
}

/// A design of zeros has no coefficients to estimate, and nothing panics.
#[test]
fn zero_design() {
    let model = LinearModel::ordinary(&Matrix::zeros(4, 1), &[1.0, 2.0, 3.0, 4.0]).unwrap();
    assert_eq!(model.rank(), 0);
    let sandwich = model.sandwich().unwrap();
    let robust = sandwich.heteroskedastic(HcCorrection::Hc4).unwrap();
    assert_eq!(robust.matrix[(0, 0)], 0.0);
    let labels: &[usize] = &[0, 0, 1, 1];
    for (dimensions, kind) in [
        (vec![labels], ClusterCorrection::Cr2),
        (vec![labels, &[0, 1, 0, 1]], ClusterCorrection::Cr1),
    ] {
        let robust = sandwich.clustered(&dimensions, kind).unwrap();
        assert_eq!(robust.matrix[(0, 0)], 0.0);
    }
    assert!(sandwich.satterthwaite(&[1.0], None).is_err());
}

#[test]
fn unsuitable_clusters() {
    let sandwich = sandwich();
    let labels: &[usize] = &[0, 0, 1, 1, 2];
    let single: &[usize] = &[7; 5];
    let error = |dimensions: &[&[usize]], kind| sandwich.clustered(dimensions, kind).unwrap_err();
    assert_eq!(
        error(&[labels, single], ClusterCorrection::Cr1),
        ModelError::TooFewClusters { dimension: 1 }
    );
    assert_eq!(
        error(&[labels, labels], ClusterCorrection::Cr3),
        ModelError::OneWayOnly
    );
    assert!(matches!(
        error(&[], ClusterCorrection::Cr0),
        ModelError::Shape(_)
    ));
    assert!(matches!(
        error(&[&labels[1..]], ClusterCorrection::Cr0),
        ModelError::Shape(_)
    ));
}

#[test]
fn unsuitable_times() {
    let sandwich = sandwich();
    let hac = Hac::newey_west(1);
    let result = sandwich.autocorrelated(&[1, 2, 3, 3, 4], None, &hac);
    assert_eq!(result.unwrap_err(), ModelError::DuplicateTime { time: 3 });
    let result = sandwich.driscoll_kraay(&[1; 5], &hac);
    assert_eq!(
        result.unwrap_err(),
        ModelError::TooFewClusters { dimension: 0 }
    );
    for bandwidth in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let result = sandwich.autocorrelated(&[1, 2, 3, 4, 5], None, &Hac { bandwidth, ..hac });
        assert_eq!(result.unwrap_err(), ModelError::InvalidBandwidth);
    }
}

#[test]
fn redundant_hypotheses() {
    let twice = Matrix::from_rows(2, 2, &[1.0, 1.0, 2.0, 2.0]).unwrap();
    let result = wald(&[1.0, 2.0], &Matrix::identity(2), &twice, &[0.0, 0.0]);
    assert_eq!(result.unwrap_err(), ModelError::SingularHypotheses);
}
