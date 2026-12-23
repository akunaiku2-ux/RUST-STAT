//! Properties that hold for every problem of a kind.

use proptest::prelude::*;
use stat_linalg::{Cholesky, Matrix};
use stat_optim::{
    Control, NonlinearFit, bfgs, derivative, lbfgs, nelder_mead, newton, nonlinear_least_squares,
};

const N: usize = 3;

/// `x'Ax / 2 - b'x` with `A = I + G'G`.
fn quadratic(g: &[f64], b: &[f64]) -> (Matrix, impl Fn(&[f64], &mut [f64]) -> f64) {
    let a = Matrix::from_fn(N, N, |i, j| {
        let product: f64 = (0..N).map(|k| g[k * N + i] * g[k * N + j]).sum();
        product + if i == j { 1.0 } else { 0.0 }
    });
    let (matrix, b) = (a.clone(), b.to_vec());
    let f = move |x: &[f64], gradient: &mut [f64]| {
        let ax = matrix.multiply_vector(x).unwrap();
        let mut value = 0.0;
        for i in 0..N {
            gradient[i] = ax[i] - b[i];
            value += x[i] * (0.5 * ax[i] - b[i]);
        }
        value
    };
    (a, f)
}

/// Exponential decay with an offset; parameter `j` is measured in units of `2^units[j]`.
fn decay(y: &[f64], units: [i32; 3]) -> NonlinearFit {
    let unit = units.map(|unit| 2.0_f64.powi(unit));
    let start = [1.0 / unit[0], 0.5 / unit[1], 0.1 / unit[2]];
    nonlinear_least_squares(
        |b, residuals, mut jacobian| {
            for (i, y) in y.iter().enumerate() {
                let t = i as f64;
                let e = libm::exp(-(b[1] * unit[1]) * t);
                residuals[i] = b[0] * unit[0] * e + b[2] * unit[2] - y;
                if let Some(jacobian) = &mut jacobian {
                    jacobian[(i, 0)] = unit[0] * e;
                    jacobian[(i, 1)] = -(b[0] * unit[0]) * t * e * unit[1];
                    jacobian[(i, 2)] = unit[2];
                }
            }
        },
        y.len(),
        &start,
        Control::default(),
    )
    .unwrap()
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(20000))]
    #[test]
    fn quadratics_are_solved(
        g in prop::collection::vec(-3.0_f64..3.0, N * N),
        b in prop::collection::vec(-5.0_f64..5.0, N),
        start in prop::collection::vec(-10.0_f64..10.0, N),
    ) {
        let (a, f) = quadratic(&g, &b);
        let exact = Cholesky::new(&a).unwrap().solve(&b).unwrap();
        let results = [
            (1e-7, bfgs(&f, &start, Control::default())),
            (1e-7, lbfgs(&f, &start, Control::default())),
            (1e-10, newton(&f, |_| a.clone(), &start, Control::default())),
            (1e-5, nelder_mead(
                |x| f(x, &mut [0.0; N]), &start, &[1.0; N], Control::default(),
            )),
        ];
        for (index, (tolerance, result)) in results.into_iter().enumerate() {
            let result = result.unwrap();
            for (x, exact) in result.x.iter().zip(&exact) {
                prop_assert!(
                    (x - exact).abs() <= tolerance * (1.0 + exact.abs()),
                    "algorithm {index}: {result:?}, not {exact:?}"
                );
            }
        }
    }

    /// Powers of two change the units without rounding, so not even the last bit may change.
    #[test]
    fn units_of_parameters_do_not_matter(
        noise in prop::collection::vec(-0.05_f64..0.05, 8),
        units in prop::array::uniform3(-30_i32..30),
    ) {
        let y: Vec<f64> = (0..8)
            .map(|i| 2.0 * libm::exp(-0.7 * f64::from(i)) + 0.5 + noise[i as usize])
            .collect();
        let (plain, scaled) = (decay(&y, [0; 3]), decay(&y, units));
        prop_assert_eq!(plain.evaluations, scaled.evaluations);
        for j in 0..3 {
            prop_assert_eq!(plain.x[j], scaled.x[j] * 2.0_f64.powi(units[j]));
        }
    }

    #[test]
    fn numerical_derivatives(x in prop::array::uniform2(-2.0_f64..2.0)) {
        let f = |x: &[f64]| libm::exp(x[0]) * libm::sin(x[1]) + x[0] * x[1] * x[1];
        let (e, s, c) = (libm::exp(x[0]), libm::sin(x[1]), libm::cos(x[1]));
        let gradient = [e * s + x[1] * x[1], e * c + 2.0 * x[0] * x[1]];
        let mixed = e * c + 2.0 * x[1];
        let hessian = [[e * s, mixed], [mixed, 2.0 * x[0] - e * s]];

        let numerical = derivative::gradient(f, &x);
        let from_values = derivative::hessian(f, &x);
        let from_gradient = derivative::hessian_from_gradient(
            |x, out| out.copy_from_slice(&derivative::gradient(f, x)), &x,
        );
        for i in 0..2 {
            prop_assert!((numerical[i] - gradient[i]).abs() < 1e-10);
            for j in 0..2 {
                prop_assert!((from_values[(i, j)] - hessian[i][j]).abs() < 1e-7);
                prop_assert!((from_gradient[(i, j)] - hessian[i][j]).abs() < 1e-7);
            }
        }
    }
}
