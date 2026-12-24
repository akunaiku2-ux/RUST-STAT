use stat_linalg::Matrix;
use stat_ts::{
    Initial, LagPolynomial, PartialMethod, StateSpace, TimeSeriesError, Varying, autocorrelation,
    cross_correlation, ljung_box, partial_autocorrelation,
};

use crate::{column, diagonal};

#[test]
fn series() {
    let r = autocorrelation(&[1.0, f64::NAN, 2.0], 1);
    assert_eq!(r, Err(TimeSeriesError::MissingValue { time: 1 }));
    assert_eq!(
        autocorrelation(&[0.1; 9], 2),
        Err(TimeSeriesError::Constant)
    );
    assert!(matches!(
        autocorrelation(&[1.0, 2.0], 2),
        Err(TimeSeriesError::TooShort(_))
    ));
    assert!(autocorrelation(&[1.0, 2.0], 0).is_err());
    assert!(cross_correlation(&[1.0, 2.0], &[1.0], 1).is_err());
    assert!(ljung_box(&[0.1, 0.2], 2, 0).is_err());
    let y = [1.0, 3.0, 2.0, 5.0, 4.0];
    assert!(partial_autocorrelation(&y, 2, PartialMethod::Regression).is_err());
    // Exactly alternating: the second lag repeats the first.
    let y: Vec<f64> = (0..12).map(|t| f64::from(t % 2)).collect();
    assert!(partial_autocorrelation(&y, 2, PartialMethod::Regression).is_err());
}

#[test]
fn polynomials() {
    assert!(LagPolynomial::new(vec![]).is_err());
    assert!(LagPolynomial::new(vec![0.0, 1.0]).is_err());
    assert!(LagPolynomial::new(vec![1.0, f64::NAN]).is_err());
    assert!(LagPolynomial::difference(0, 1, 1).is_err());
    let polynomial = LagPolynomial::difference(2, 0, 0).unwrap();
    assert!(polynomial.undo(&[1.0], &[1.0]).is_err());
}

#[test]
fn models() {
    let one = || Matrix::identity(1);
    assert!(StateSpace::new(one(), Matrix::identity(2), one(), one()).is_err());
    assert!(StateSpace::new(one(), diagonal(&[-1.0]), one(), one()).is_err());
    assert!(StateSpace::new(one(), diagonal(&[f64::NAN]), one(), one()).is_err());
    let asymmetric = Matrix::from_rows(2, 2, &[1.0, 0.5, 0.2, 1.0]).unwrap();
    assert!(
        StateSpace::new(
            Matrix::identity(2),
            asymmetric,
            Matrix::identity(2),
            Matrix::identity(2)
        )
        .is_err()
    );

    let walk = StateSpace::new(one(), one(), one(), one()).unwrap();
    assert_eq!(
        Initial::stationary(&walk),
        Err(TimeSeriesError::NotStationary)
    );
    assert!(
        walk.filter(&Matrix::zeros(3, 2), &Initial::diffuse(1))
            .is_err()
    );
    assert!(walk.filter(&column(&[1.0]), &Initial::diffuse(2)).is_err());
    assert!(
        walk.filter(&column(&[f64::INFINITY]), &Initial::diffuse(1))
            .is_err()
    );
    let known = Initial::known(vec![0.0], diagonal(&[-1.0]));
    assert!(walk.filter(&column(&[1.0]), &known).is_err());
    let varying = StateSpace {
        design: Varying::ByTime(vec![one(); 2]),
        ..walk
    };
    assert!(
        varying
            .filter(&column(&[1.0, 2.0, 3.0]), &Initial::diffuse(1))
            .is_err()
    );

    // The first state depends on the second one, which is a random walk.
    let transition = Matrix::from_rows(2, 2, &[0.5, 1.0, 0.0, 1.0]).unwrap();
    let design = Matrix::from_rows(1, 2, &[1.0, 0.0]).unwrap();
    let mixed = StateSpace::new(design, one(), transition, Matrix::identity(2)).unwrap();
    assert!(Initial::partly_stationary(&mixed, &[true, false]).is_err());
    assert!(Initial::partly_stationary(&mixed, &[true]).is_err());
}

/// Correlations of 0.9, 0.9 and -0.9 are impossible.
#[test]
fn an_indefinite_covariance() {
    let noise = Matrix::from_rows(3, 3, &[1.0, 0.9, 0.9, 0.9, 1.0, -0.9, 0.9, -0.9, 1.0]).unwrap();
    let model = StateSpace::new(
        Matrix::zeros(3, 1),
        noise,
        Matrix::identity(1),
        Matrix::identity(1),
    )
    .unwrap();
    let y = Matrix::zeros(1, 3);
    assert!(matches!(
        model.filter(&y, &Initial::diffuse(1)),
        Err(TimeSeriesError::Invalid(_))
    ));
}
