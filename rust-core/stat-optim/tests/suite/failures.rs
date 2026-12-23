//! Problems without a usable solution, limits and cancellation.

use std::ops::ControlFlow;

use stat_linalg::Matrix;
use stat_optim::{
    Control, OptimError, Progress, bfgs, lbfgs, nelder_mead, newton, nonlinear_least_squares,
};

fn rosenbrock(x: &[f64], gradient: &mut [f64]) -> f64 {
    let (a, b) = (1.0 - x[0], x[1] - x[0] * x[0]);
    gradient[0] = -2.0 * a - 400.0 * x[0] * b;
    gradient[1] = 200.0 * b;
    a * a + 100.0 * b * b
}

fn rosenbrock_hessian(x: &[f64]) -> Matrix {
    Matrix::from_fn(2, 2, |i, j| match (i, j) {
        (0, 0) => 2.0 + 1200.0 * x[0] * x[0] - 400.0 * x[1],
        (1, 1) => 200.0,
        _ => -400.0 * x[0],
    })
}

/// Residuals of the same function.
fn rosenbrock_model(x: &[f64], residuals: &mut [f64], jacobian: Option<&mut Matrix>) {
    residuals[0] = 10.0 * (x[1] - x[0] * x[0]);
    residuals[1] = 1.0 - x[0];
    if let Some(jacobian) = jacobian {
        jacobian[(0, 0)] = -20.0 * x[0];
        jacobian[(0, 1)] = 10.0;
        jacobian[(1, 0)] = -1.0;
        jacobian[(1, 1)] = 0.0;
    }
}

/// Runs every algorithm on Rosenbrock's function.
fn run_all(start: &[f64], mut control: impl FnMut(&mut dyn FnMut(Control))) -> Vec<OptimError> {
    let mut errors = Vec::new();
    control(&mut |control| errors.extend(bfgs(rosenbrock, start, control).err()));
    control(&mut |control| errors.extend(lbfgs(rosenbrock, start, control).err()));
    control(&mut |control| {
        errors.extend(newton(rosenbrock, rosenbrock_hessian, start, control).err());
    });
    control(&mut |control| {
        let value = |x: &[f64]| rosenbrock(x, &mut [0.0; 2]);
        errors.extend(nelder_mead(value, start, &[0.1, 0.1], control).err());
    });
    control(&mut |control| {
        errors.extend(nonlinear_least_squares(rosenbrock_model, 2, start, control).err());
    });
    errors
}

#[test]
fn every_algorithm_can_be_cancelled() {
    let errors = run_all(&[-1.2, 1.0], |run| {
        let mut calls = 0;
        let mut observer = |progress: Progress| {
            calls += 1;
            assert_eq!(progress.iteration, calls);
            if calls == 3 {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        run(Control {
            observer: Some(&mut observer),
            ..Control::default()
        });
        assert_eq!(calls, 3);
    });
    assert_eq!(errors, vec![OptimError::Cancelled; 5]);
}

#[test]
fn iteration_limit_is_an_error() {
    let errors = run_all(&[-1.2, 1.0], |run| {
        run(Control {
            max_iterations: 2,
            ..Control::default()
        });
    });
    assert_eq!(errors.len(), 5);
    for error in errors {
        assert!(
            matches!(&error, OptimError::IterationLimit { value, .. } if *value < 24.3),
            "{error:?}"
        );
    }
}

#[test]
fn start_must_be_finite() {
    for x in [f64::NAN, f64::INFINITY] {
        let errors = run_all(&[x, 1.0], |run| run(Control::default()));
        assert_eq!(errors, vec![OptimError::NonFiniteStart; 5]);
    }
}

#[test]
fn shapes_are_checked() {
    let errors = run_all(&[], |run| run(Control::default()));
    assert_eq!(errors.len(), 5);
    for error in errors {
        assert!(matches!(error, OptimError::Shape(_)), "{error:?}");
    }
    let one = nonlinear_least_squares(rosenbrock_model, 1, &[0.0, 0.0], Control::default());
    assert!(matches!(one, Err(OptimError::Shape(_))));
    let flat = nelder_mead(|x| x[0], &[0.0], &[0.0], Control::default());
    assert!(matches!(flat, Err(OptimError::Shape(_))));
    let hessian = |_: &[f64]| Matrix::zeros(1, 1);
    let wrong = newton(rosenbrock, hessian, &[0.0, 0.0], Control::default());
    assert!(matches!(wrong, Err(OptimError::Shape(_))));
}

#[test]
fn newton_reports_saddle_points() {
    let saddle = |x: &[f64], gradient: &mut [f64]| {
        gradient[0] = 2.0 * x[0];
        gradient[1] = -2.0 * x[1];
        x[0] * x[0] - x[1] * x[1]
    };
    let hessian = |_: &[f64]| Matrix::from_fn(2, 2, |i, j| [[2.0, 0.0], [0.0, -2.0]][i][j]);
    // Both starts lead to the saddle: nothing points to the second parameter.
    for start in [[0.0, 0.0], [1.0, 0.0]] {
        let result = newton(saddle, hessian, &start, Control::default());
        assert!(
            matches!(result, Err(OptimError::NotAMinimum { .. })),
            "{result:?}"
        );
    }
}

#[test]
fn newton_leaves_the_region_of_negative_curvature() {
    // x^4 / 4 - x^2 / 2 has a maximum at 0 and minima at -1 and 1.
    let result = newton(
        |x, gradient| {
            gradient[0] = x[0] * x[0] * x[0] - x[0];
            0.25 * x[0] * x[0] * x[0] * x[0] - 0.5 * x[0] * x[0]
        },
        |x| Matrix::from_fn(1, 1, |_, _| 3.0 * x[0] * x[0] - 1.0),
        &[0.1],
        Control::default(),
    );
    assert!((result.unwrap().x[0] - 1.0).abs() < 1e-12);
}

#[test]
fn unbounded_functions_have_no_minimum() {
    let line = |x: &[f64], gradient: &mut [f64]| {
        gradient[0] = 1.0;
        x[0]
    };
    for result in [
        bfgs(line, &[0.0], Control::default()),
        lbfgs(line, &[0.0], Control::default()),
        newton(
            line,
            |_| Matrix::zeros(1, 1),
            &[0.0],
            Control::default(),
        ),
        nelder_mead(|x| x[0], &[0.0], &[1.0], Control::default()),
    ] {
        assert!(result.is_err(), "{result:?}");
    }
}

#[test]
fn wrong_derivatives_are_noticed() {
    let wrong = |x: &[f64], gradient: &mut [f64]| {
        let value = rosenbrock(x, gradient);
        gradient[0] = -gradient[0];
        gradient[1] = -gradient[1];
        value
    };
    let start = [-1.2, 1.0];
    for result in [
        bfgs(wrong, &start, Control::default()),
        lbfgs(wrong, &start, Control::default()),
    ] {
        assert!(
            matches!(result, Err(OptimError::NoDecrease { .. })),
            "{result:?}"
        );
    }
    let model = |x: &[f64], residuals: &mut [f64], jacobian: Option<&mut Matrix>| {
        residuals[0] = x[0] - 1.0;
        residuals[1] = 1.0;
        if let Some(jacobian) = jacobian {
            jacobian[(0, 0)] = -1.0;
            jacobian[(1, 0)] = 0.0;
        }
    };
    let fit = nonlinear_least_squares(model, 2, &[3.0], Control::default());
    assert!(
        matches!(fit, Err(OptimError::NoDecrease { .. })),
        "{fit:?}"
    );
}

#[test]
fn invalid_regions_are_avoided() {
    // x - ln x, defined for positive x only; the first steps from 0.01 leave that range.
    let f = |x: &[f64], gradient: &mut [f64]| {
        gradient[0] = 1.0 - 1.0 / x[0];
        x[0] - libm::log(x[0])
    };
    let hessian = |x: &[f64]| Matrix::from_fn(1, 1, |_, _| 1.0 / (x[0] * x[0]));
    for start in [0.01, 50.0] {
        for result in [
            bfgs(f, &[start], Control::default()),
            lbfgs(f, &[start], Control::default()),
            newton(f, hessian, &[start], Control::default()),
            nelder_mead(|x| f(x, &mut [0.0]), &[start], &[-1.0], Control::default()),
        ] {
            let result = result.unwrap();
            assert!((result.x[0] - 1.0).abs() < 1e-7, "{result:?}");
        }
    }
    let fit = nonlinear_least_squares(
        |x, residuals, jacobian| {
            residuals[0] = libm::log(x[0]);
            if let Some(jacobian) = jacobian {
                jacobian[(0, 0)] = 1.0 / x[0];
            }
        },
        1,
        &[50.0],
        Control::default(),
    );
    assert!((fit.unwrap().x[0] - 1.0).abs() < 1e-12);
}

#[test]
fn redundant_parameters_reduce_the_rank() {
    // Only the product of the parameters matters.
    let y = [1.1, 1.9, 3.2];
    let fit = nonlinear_least_squares(
        |b, residuals, mut jacobian| {
            for (i, y) in y.iter().enumerate() {
                let x = (i + 1) as f64;
                residuals[i] = b[0] * b[1] * x - y;
                if let Some(jacobian) = &mut jacobian {
                    jacobian[(i, 0)] = b[1] * x;
                    jacobian[(i, 1)] = b[0] * x;
                }
            }
        },
        y.len(),
        &[1.0, 3.0],
        Control::default(),
    )
    .unwrap();
    assert_eq!(fit.rank, 1);
    assert!(fit.inverse_cross_product.is_none());
    assert!((fit.x[0] * fit.x[1] - 14.5 / 14.0).abs() < 1e-10);
}
