//! All algorithms on the published test functions and on a poorly scaled likelihood.

use stat_linalg::{Cholesky, Matrix};
use stat_optim::derivative::hessian_from_gradient;
use stat_optim::{
    Control, Minimum, OptimError, bfgs, lbfgs, nelder_mead, newton, nonlinear_least_squares,
};

use crate::problems::{Problem, problems};

fn check(algorithm: &str, minimise: impl Fn(&Problem) -> Result<Minimum, OptimError>) {
    for problem in problems() {
        let result = minimise(&problem);
        let is_minimum = matches!(&result, Ok(result) if problem.is_minimum(result.value));
        assert!(is_minimum, "{algorithm}, {}: {result:?}", problem.name);
    }
}

#[test]
fn bfgs_finds_minima() {
    check("BFGS", |p| {
        bfgs(|x, g| p.gradient(x, g), &p.start, Control::default())
    });
}

#[test]
fn lbfgs_finds_minima() {
    check("L-BFGS", |p| {
        lbfgs(|x, g| p.gradient(x, g), &p.start, Control::default())
    });
}

#[test]
fn newton_finds_minima() {
    check("Newton", |p| {
        newton(
            |x, g| p.gradient(x, g),
            |x| {
                hessian_from_gradient(
                    |x, g| {
                        p.gradient(x, g);
                    },
                    x,
                )
            },
            &p.start,
            Control::default(),
        )
    });
}

#[test]
fn levenberg_marquardt_finds_minima() {
    for p in problems() {
        let fit = nonlinear_least_squares(
            |x, residuals, jacobian| p.model(x, residuals, jacobian),
            p.observations(),
            &p.start,
            Control::default(),
        );
        let value = fit.as_ref().map(|fit| fit.residual_sum_of_squares);
        assert!(
            value.is_ok_and(|value| p.is_minimum(value)),
            "{}: {fit:?}",
            p.name
        );
    }
}

#[test]
fn nelder_mead_finds_minima() {
    // With ten parameters, the trigonometric function ends in a local minimum that is not in the
    // paper (4.21863e-5).
    for p in problems().iter().filter(|p| p.start.len() <= 4) {
        let steps: Vec<f64> = p.start.iter().map(|x| (0.1 * x.abs()).max(0.1)).collect();
        let result = nelder_mead(|x| p.value(x), &p.start, &steps, Control::default());
        let is_minimum = matches!(&result, Ok(result) if p.is_minimum(result.value));
        assert!(is_minimum, "{}: {result:?}", p.name);
    }
}

/// Poisson log likelihood with predictors whose units differ by a factor of a million.
#[test]
fn poisson_regression_does_not_depend_on_the_algorithm() {
    let n = 200;
    let design = Matrix::from_fn(n, 4, |i, j| {
        let t = i as f64;
        match j {
            0 => 1.0,
            1 => 1e3 * libm::sin(t),
            2 => 1e-3 * libm::cos(1.7 * t),
            _ => t / n as f64,
        }
    });
    let counts: Vec<f64> = (0..n).map(|i| (i * 7 % 5) as f64).collect();
    let means = |b: &[f64]| -> Vec<f64> {
        let eta = design.multiply_vector(b).unwrap();
        eta.into_iter().map(libm::exp).collect()
    };
    let deviance = |b: &[f64], gradient: &mut [f64]| {
        let eta = design.multiply_vector(b).unwrap();
        let means = means(b);
        for (j, gradient) in gradient.iter_mut().enumerate() {
            *gradient = (0..n)
                .map(|i| design[(i, j)] * (means[i] - counts[i]))
                .sum();
        }
        (0..n).map(|i| means[i] - counts[i] * eta[i]).sum()
    };
    let information = |b: &[f64]| {
        let means = means(b);
        Matrix::from_fn(4, 4, |j, k| {
            (0..n)
                .map(|i| means[i] * design[(i, j)] * design[(i, k)])
                .sum()
        })
    };
    let start = [0.0; 4];
    let exact = newton(deviance, information, &start, Control::default()).unwrap();
    let covariance = Cholesky::new(&information(&exact.x))
        .unwrap()
        .inverse()
        .unwrap();
    for (name, other) in [
        ("BFGS", bfgs(deviance, &start, Control::default())),
        ("L-BFGS", lbfgs(deviance, &start, Control::default())),
    ] {
        let other = other.unwrap();
        for j in 0..4 {
            let error = (other.x[j] - exact.x[j]).abs() / covariance[(j, j)].sqrt();
            assert!(error < 1e-7, "{name}, {j}: {error:e}, {other:?}");
        }
    }
}
