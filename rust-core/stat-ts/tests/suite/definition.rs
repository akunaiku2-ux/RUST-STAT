//! Filter and smoother against the joint normal distribution of all states and observations.

use std::f64::consts::PI;

use proptest::prelude::*;
use stat_linalg::{Cholesky, Matrix, SymmetricEigen, least_squares};
use stat_ts::{
    Initial, LagPolynomial, PartialMethod, StateSpace, Varying, autocorrelation, cross_correlation,
    partial_autocorrelation,
};

const TIMES: usize = 7;

#[derive(Debug, Clone)]
struct Case {
    model: StateSpace,
    initial: Initial,
    y: Matrix,
}

fn square(values: &[f64], k: usize) -> Matrix {
    let root = Matrix::from_columns(k, k, values[..k * k].to_vec()).unwrap();
    let product = root.multiply(&root.transpose()).unwrap();
    Matrix::from_fn(k, k, |i, j| {
        product[(i, j)] + if i == j { 0.1 } else { 0.0 }
    })
}

fn case() -> impl Strategy<Value = Case> {
    (1_usize..=3, 1_usize..=2, 0_usize..=3).prop_flat_map(|(m, p, q)| {
        let numbers = |count: usize| prop::collection::vec(-1.0..1.0_f64, count);
        (
            numbers(TIMES * p * m),
            numbers(TIMES * m * m),
            (numbers(4), numbers(9), numbers(9)),
            (numbers(p), numbers(m), numbers(m)),
            numbers(TIMES * p),
            prop::collection::vec(prop::bool::weighted(0.25), TIMES * p),
        )
            .prop_map(
                move |(design, transition, (h, v, start), (d, c, mean), y, missing)| {
                    let q = q.min(m);
                    let designs = design.chunks(p * m);
                    let transitions = transition.chunks(m * m);
                    let known = square(&start, m);
                    Case {
                        model: StateSpace {
                            design: Varying::ByTime(
                                designs
                                    .map(|z| Matrix::from_columns(p, m, z.to_vec()).unwrap())
                                    .collect(),
                            ),
                            observation_covariance: Varying::Constant(square(&h, p)),
                            observation_intercept: Varying::Constant(d),
                            transition: Varying::ByTime(
                                transitions
                                    .map(|t| Matrix::from_columns(m, m, t.to_vec()).unwrap())
                                    .collect(),
                            ),
                            state_covariance: Varying::Constant(square(&v, m)),
                            state_intercept: Varying::Constant(c),
                        },
                        initial: Initial {
                            mean,
                            // The last states are known.
                            covariance: Matrix::from_fn(m, m, |i, j| {
                                if i >= q && j >= q { known[(i, j)] } else { 0.0 }
                            }),
                            diffuse: Matrix::from_fn(m, q, |i, j| f64::from(u8::from(i == j))),
                        },
                        y: Matrix::from_fn(TIMES, p, |t, j| {
                            if missing[t * p + j] {
                                f64::NAN
                            } else {
                                3.0 * y[t * p + j]
                            }
                        }),
                    }
                },
            )
    })
}

struct Direct {
    log_likelihood: f64,
    states: Vec<f64>,
    covariance: Matrix,
}

fn product(a: &Matrix, b: &Matrix) -> Matrix {
    a.multiply(b).unwrap()
}

impl Case {
    /// `None` if the data hardly determine the starting values.
    fn direct(&self) -> Option<Direct> {
        let (m, p) = (self.model.states(), self.model.series());
        let q = self.initial.diffuse.columns();
        let size = TIMES * m;
        // Every state is `mean + spread * (e_0, u_0, u_1, ...) + load * delta`.
        let mut mean = self.initial.mean.clone();
        let mut load = self.initial.diffuse.clone();
        let mut covariance = Matrix::zeros(size, size);
        for i in 0..m {
            for j in 0..m {
                covariance[(i, j)] = self.initial.covariance[(i, j)];
            }
        }
        let mut means = mean.clone();
        let mut loads = Matrix::zeros(size, q);
        let put = |loads: &mut Matrix, t: usize, load: &Matrix| {
            for i in 0..m {
                for j in 0..q {
                    loads[(t * m + i, j)] = load[(i, j)];
                }
            }
        };
        put(&mut loads, 0, &load);
        for t in 1..TIMES {
            let transition = self.model.transition.at(t - 1);
            mean = transition.multiply_vector(&mean).unwrap();
            for (value, c) in mean.iter_mut().zip(self.model.state_intercept.at(t - 1)) {
                *value += c;
            }
            means.extend(&mean);
            if q > 0 {
                load = product(transition, &load);
            }
            put(&mut loads, t, &load);
            for other in 0..t * m {
                for i in 0..m {
                    let value = (0..m)
                        .map(|l| transition[(i, l)] * covariance[((t - 1) * m + l, other)])
                        .sum();
                    covariance[(t * m + i, other)] = value;
                    covariance[(other, t * m + i)] = value;
                }
            }
            let noise = self.model.state_covariance.at(t - 1);
            for i in 0..m {
                for j in 0..m {
                    let value: f64 = (0..m)
                        .map(|l| covariance[(t * m + i, (t - 1) * m + l)] * transition[(j, l)])
                        .sum();
                    covariance[(t * m + i, t * m + j)] = value + noise[(i, j)];
                }
            }
        }
        let present: Vec<(usize, usize)> = (0..TIMES)
            .flat_map(|t| (0..p).map(move |j| (t, j)))
            .filter(|&(t, j)| !self.y[(t, j)].is_nan())
            .collect();
        let k = present.len();
        if k == 0 || k < q {
            return None;
        }
        let z = Matrix::from_fn(k, size, |i, c| {
            let (t, j) = present[i];
            if c / m == t {
                self.model.design.at(t)[(j, c % m)]
            } else {
                0.0
            }
        });
        let h = self.model.observation_covariance.at(0);
        let zc = product(&z, &covariance);
        let spread = product(&zc, &z.transpose());
        let omega = Matrix::from_fn(k, k, |i, j| {
            let same = if present[i].0 == present[j].0 {
                h[(present[i].1, present[j].1)]
            } else {
                0.0
            };
            0.5 * (spread[(i, j)] + spread[(j, i)]) + same
        });
        let inverse = Cholesky::new(&omega).unwrap().inverse().unwrap();
        let fitted = z.multiply_vector(&means).unwrap();
        let d = self.model.observation_intercept.at(0);
        let mut e: Vec<f64> = (0..k)
            .map(|i| self.y[present[i]] - d[present[i].1] - fitted[i])
            .collect();

        let log_determinant = |matrix: &Matrix| -> f64 {
            SymmetricEigen::new(matrix)
                .unwrap()
                .values
                .iter()
                .map(|v| libm::log(*v))
                .sum()
        };
        let mut value = k as f64 * libm::log(2.0 * PI) + log_determinant(&omega);
        let gain = product(&zc.transpose(), &inverse);
        let removed = product(&gain, &zc);
        let mut states = means;
        let mut result = Matrix::from_fn(size, size, |i, j| covariance[(i, j)] - removed[(i, j)]);
        if q > 0 {
            // Generalised least squares for the unknown starting values.
            let w = product(&z, &loads);
            let weighted = product(&w.transpose(), &inverse);
            let information = product(&weighted, &w);
            let information = Matrix::from_fn(q, q, |i, j| {
                0.5 * (information[(i, j)] + information[(j, i)])
            });
            let values = SymmetricEigen::new(&information).unwrap().values;
            if values.iter().any(|v| *v < 1e-2) {
                return None;
            }
            value += log_determinant(&information);
            let unknown = Cholesky::new(&information).unwrap().inverse().unwrap();
            let delta = product(&unknown, &weighted).multiply_vector(&e).unwrap();
            for (e, part) in e.iter_mut().zip(w.multiply_vector(&delta).unwrap()) {
                *e -= part;
            }
            for (state, part) in states
                .iter_mut()
                .zip(loads.multiply_vector(&delta).unwrap())
            {
                *state += part;
            }
            let explained = product(&gain, &w);
            let rest = Matrix::from_fn(size, q, |i, j| loads[(i, j)] - explained[(i, j)]);
            let extra = product(&product(&rest, &unknown), &rest.transpose());
            result = Matrix::from_fn(size, size, |i, j| result[(i, j)] + extra[(i, j)]);
        }
        let scaled = inverse.multiply_vector(&e).unwrap();
        value += e.iter().zip(&scaled).map(|(a, b)| a * b).sum::<f64>();
        for (state, part) in states.iter_mut().zip(gain.multiply_vector(&e).unwrap()) {
            *state += part;
        }
        Some(Direct {
            log_likelihood: -0.5 * value,
            states,
            covariance: result,
        })
    }
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 20_000, max_global_rejects: 1_000_000, ..ProptestConfig::default() })]

    #[test]
    fn filter_and_smoother(case in case()) {
        let direct = case.direct();
        prop_assume!(direct.is_some());
        let direct = direct.unwrap();
        let filtered = case.model.filter(&case.y, &case.initial).unwrap();
        prop_assume!(filtered.undetermined == 0);
        prop_assert_eq!(filtered.used_for_start, case.initial.diffuse.columns());
        let m = case.model.states();
        prop_assert!((filtered.log_likelihood - direct.log_likelihood).abs() < 1e-8);
        let smoothed = case.model.smooth(&filtered).unwrap();
        for t in 0..TIMES {
            for i in 0..m {
                let (actual, expected) = (smoothed.states[(t, i)], direct.states[t * m + i]);
                prop_assert!((actual - expected).abs() < 1e-7, "{t} {i}: {actual} {expected}");
                for j in 0..m {
                    let actual = smoothed.covariances[t][(i, j)];
                    let expected = direct.covariance[(t * m + i, t * m + j)];
                    prop_assert!((actual - expected).abs() < 1e-7, "{t} {i} {j}: {actual} {expected}");
                }
            }
        }
        // At the last time both know all observations.
        for j in 0..m {
            let last = filtered.filtered_states[(TIMES - 1, j)];
            prop_assert!((last - smoothed.states[(TIMES - 1, j)]).abs() < 1e-7);
        }
    }

    #[test]
    fn differences_can_be_undone(
        y in prop::collection::vec(-10.0..10.0_f64, 20),
        order in 0_usize..3,
        seasonal in 0_usize..2,
        future in prop::collection::vec(-10.0..10.0_f64, 1..8),
    ) {
        let polynomial = LagPolynomial::difference(order, seasonal, 4).unwrap();
        let levels = polynomial.undo(&y, &future).unwrap();
        let mut all = y.clone();
        all.extend(&levels);
        let again = polynomial.apply(&all);
        for (a, b) in again[again.len() - future.len()..].iter().zip(&future) {
            prop_assert!((a - b).abs() < 1e-9);
        }
    }

    /// The quotient times the divisor gives the dividend again.
    #[test]
    fn quotient_of_polynomials(
        a in prop::collection::vec(-0.9..0.9_f64, 0..4),
        b in prop::collection::vec(-0.9..0.9_f64, 0..4),
    ) {
        let numerator = LagPolynomial::moving_average(&a).unwrap();
        let divisor = LagPolynomial::autoregressive(&b).unwrap();
        let quotient = LagPolynomial::new(numerator.divide(&divisor, 9)).unwrap();
        let back = quotient.multiply(&divisor);
        for j in 0..9 {
            let expected = numerator.coefficients().get(j).copied().unwrap_or(0.0);
            prop_assert!((back.coefficients()[j] - expected).abs() < 1e-10);
        }
    }

    #[test]
    fn correlations(
        y in prop::collection::vec(-5.0..5.0_f64, 12..40),
        shift in -100.0..100.0_f64,
        scale in 1e-3..1e3_f64,
    ) {
        let n = y.len();
        let result = autocorrelation(&y, 4).unwrap();
        let moved: Vec<f64> = y.iter().map(|v| shift + scale * v).collect();
        let other = autocorrelation(&moved, 4).unwrap();
        for k in 0..4 {
            prop_assert!((result.values[k] - other.values[k]).abs() < 1e-7);
        }
        let mean = y.iter().sum::<f64>() / n as f64;
        let covariance = |k: usize| {
            (0..n - k).map(|t| (y[t] - mean) * (y[t + k] - mean)).sum::<f64>() / n as f64
        };
        prop_assert!((result.variance - covariance(0)).abs() < 1e-11);
        // Solution of the Yule-Walker equations for every order.
        let partial = partial_autocorrelation(&y, 4, PartialMethod::YuleWalker).unwrap();
        for k in 1..=4 {
            prop_assert!((result.values[k - 1] - covariance(k) / covariance(0)).abs() < 1e-11);
            let system = Matrix::from_fn(k, k, |i, j| covariance(i.abs_diff(j)));
            let right: Vec<f64> = (1..=k).map(covariance).collect();
            let phi = least_squares(&system, &right).unwrap().coefficients;
            prop_assert!((partial[k - 1] - phi[k - 1]).abs() < 1e-8);
            prop_assert!(partial[k - 1].abs() <= 1.0 + 1e-12);
        }
        // A series with itself.
        let cross = cross_correlation(&y, &y, 4).unwrap();
        prop_assert!((cross[4] - 1.0).abs() < 1e-13);
        for k in 1..=4 {
            prop_assert!((cross[4 + k] - result.values[k - 1]).abs() < 1e-13);
            prop_assert!((cross[4 - k] - cross[4 + k]).abs() < 1e-13);
        }
    }
}
