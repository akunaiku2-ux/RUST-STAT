//! Test functions of Moré, Garbow and Hillstrom (1981, doi:10.1145/355934.355936). All of them are
//! sums of squares.

use std::f64::consts::TAU;

use stat_linalg::Matrix;

use crate::dual::Dual;

pub struct Problem {
    pub name: &'static str,
    pub start: Vec<f64>,
    residuals: fn(&[Dual]) -> Vec<Dual>,
    /// Values of the local minima as printed in the paper.
    pub minima: &'static [f64],
}

impl Problem {
    /// Writes residuals and Jacobian as `nonlinear_least_squares` expects.
    pub fn model(&self, x: &[f64], out: &mut [f64], jacobian: Option<&mut Matrix>) {
        let residuals = (self.residuals)(&Dual::variables(x));
        for (out, residual) in out.iter_mut().zip(&residuals) {
            *out = residual.value;
        }
        if let Some(jacobian) = jacobian {
            for (i, residual) in residuals.iter().enumerate() {
                for j in 0..x.len() {
                    jacobian[(i, j)] = residual.slopes[j];
                }
            }
        }
    }

    pub fn observations(&self) -> usize {
        (self.residuals)(&Dual::variables(&self.start)).len()
    }

    pub fn value(&self, x: &[f64]) -> f64 {
        self.gradient(x, &mut vec![0.0; x.len()])
    }

    /// Sum of squares and its gradient.
    pub fn gradient(&self, x: &[f64], gradient: &mut [f64]) -> f64 {
        let residuals = (self.residuals)(&Dual::variables(x));
        for (j, gradient) in gradient.iter_mut().enumerate() {
            *gradient = residuals.iter().map(|r| 2.0 * r.value * r.slopes[j]).sum();
        }
        residuals.iter().map(|r| r.value * r.value).sum()
    }

    /// Whether `value` agrees with a minimum to the printed digits.
    pub fn is_minimum(&self, value: f64) -> bool {
        (self.minima.iter()).any(|minimum| (value - minimum).abs() <= 5e-6 * minimum + 1e-12)
    }
}

pub fn problems() -> Vec<Problem> {
    vec![
        Problem {
            name: "Rosenbrock",
            start: vec![-1.2, 1.0],
            residuals: |x| vec![(x[1] - x[0] * x[0]) * 10.0, -x[0] + 1.0],
            minima: &[0.0],
        },
        Problem {
            name: "extended Rosenbrock",
            start: [-1.2, 1.0].repeat(5),
            residuals: |x| {
                (x.chunks(2))
                    .flat_map(|x| [(x[1] - x[0] * x[0]) * 10.0, -x[0] + 1.0])
                    .collect()
            },
            minima: &[0.0],
        },
        Problem {
            name: "Freudenstein and Roth",
            start: vec![0.5, -2.0],
            residuals: |x| {
                vec![
                    x[0] + ((-x[1] + 5.0) * x[1] - 2.0) * x[1] - 13.0,
                    x[0] + ((x[1] + 1.0) * x[1] - 14.0) * x[1] - 29.0,
                ]
            },
            minima: &[0.0, 48.9842],
        },
        Problem {
            name: "Powell badly scaled",
            start: vec![0.0, 1.0],
            residuals: |x| {
                vec![
                    x[0] * x[1] * 1e4 - 1.0,
                    (-x[0]).exp() + (-x[1]).exp() - 1.0001,
                ]
            },
            minima: &[0.0],
        },
        Problem {
            name: "Brown badly scaled",
            start: vec![1.0, 1.0],
            residuals: |x| vec![x[0] - 1e6, x[1] - 2e-6, x[0] * x[1] - 2.0],
            minima: &[0.0],
        },
        Problem {
            name: "Beale",
            start: vec![1.0, 1.0],
            residuals: |x| {
                let term = |y: f64, power: Dual| -x[0] * (-power + 1.0) + y;
                vec![
                    term(1.5, x[1]),
                    term(2.25, x[1] * x[1]),
                    term(2.625, x[1] * x[1] * x[1]),
                ]
            },
            minima: &[0.0],
        },
        Problem {
            name: "Jennrich and Sampson",
            start: vec![0.3, 0.4],
            residuals: |x| {
                (1..=10)
                    .map(f64::from)
                    .map(|i| -(x[0] * i).exp() - (x[1] * i).exp() + 2.0 + 2.0 * i)
                    .collect()
            },
            minima: &[124.362],
        },
        Problem {
            name: "helical valley",
            start: vec![-1.0, 0.0, 0.0],
            residuals: |x| {
                let half_turn = if x[0].value < 0.0 { 0.5 } else { 0.0 };
                let angle = (x[1] / x[0]).atan() / TAU + half_turn;
                let radius = (x[0] * x[0] + x[1] * x[1]).sqrt();
                vec![(x[2] - angle * 10.0) * 10.0, (radius - 1.0) * 10.0, x[2]]
            },
            minima: &[0.0],
        },
        Problem {
            name: "Powell singular",
            start: vec![3.0, -1.0, 0.0, 1.0],
            residuals: |x| {
                let (a, b) = (x[1] - x[2] * 2.0, x[0] - x[3]);
                vec![
                    x[0] + x[1] * 10.0,
                    (x[2] - x[3]) * 5.0_f64.sqrt(),
                    a * a,
                    b * b * 10.0_f64.sqrt(),
                ]
            },
            minima: &[0.0],
        },
        Problem {
            name: "Wood",
            start: vec![-3.0, -1.0, -3.0, -1.0],
            residuals: |x| {
                vec![
                    (x[1] - x[0] * x[0]) * 10.0,
                    -x[0] + 1.0,
                    (x[3] - x[2] * x[2]) * 90.0_f64.sqrt(),
                    -x[2] + 1.0,
                    (x[1] + x[3] - 2.0) * 10.0_f64.sqrt(),
                    (x[1] - x[3]) / 10.0_f64.sqrt(),
                ]
            },
            minima: &[0.0],
        },
        Problem {
            name: "trigonometric",
            start: vec![0.1; 10],
            residuals: |x| {
                let cosines = x.iter().fold(Dual::from(0.0), |sum, x| sum + x.cos());
                (x.iter().zip(1..))
                    .map(|(x, i)| (-x.cos() + 1.0) * f64::from(i) - x.sin() - cosines + 10.0)
                    .collect()
            },
            minima: &[0.0, 2.79506e-5],
        },
    ]
}
