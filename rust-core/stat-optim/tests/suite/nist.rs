//! All 27 nonlinear regression problems of the NIST Statistical Reference Datasets, from both
//! published starting points.
//!
//! <https://www.itl.nist.gov/div898/strd/nls/nls_main.shtml>. The files are in the public domain;
//! where they come from is described in `docs/literature/optimisation.md`.

use std::f64::consts::{PI, TAU};

use stat_linalg::Matrix;
use stat_optim::{Control, NonlinearFit, OptimError, nonlinear_least_squares};

use crate::dual::Dual;

/// Predicted response at parameters `b` and predictors `x`.
type Model = fn(&[Dual], &[f64]) -> Dual;

struct Dataset {
    starts: [Vec<f64>; 2],
    /// Printed with 11 significant digits.
    certified: Vec<f64>,
    standard_errors: Vec<f64>,
    residual_sum_of_squares: f64,
    /// Response, then predictors.
    rows: Vec<Vec<f64>>,
}

impl Dataset {
    fn parse(text: &str) -> Self {
        let numbers = |line: &str| -> Vec<f64> {
            line.split_whitespace()
                .map(|word| word.parse().unwrap())
                .collect()
        };
        let mut lines = text.lines();
        let mut table = Vec::new();
        let mut residual_sum_of_squares = f64::NAN;
        for line in lines.by_ref().take(60) {
            if let Some((name, values)) = line.split_once('=') {
                if name.trim().starts_with('b') && name.trim().len() == 2 {
                    table.push(numbers(values));
                }
            } else if let Some(value) = line.strip_prefix("Residual Sum of Squares:") {
                residual_sum_of_squares = value.trim().parse().unwrap();
            }
        }
        let column = |j: usize| table.iter().map(|row| row[j]).collect::<Vec<f64>>();
        Self {
            starts: [column(0), column(1)],
            certified: column(2),
            standard_errors: column(3),
            residual_sum_of_squares,
            rows: lines
                .filter(|line| !line.trim().is_empty())
                .map(numbers)
                .collect(),
        }
    }

    fn fit(&self, model: Model, start: &[f64]) -> Result<NonlinearFit, OptimError> {
        let evaluate = |b: &[f64], residuals: &mut [f64], mut jacobian: Option<&mut Matrix>| {
            let b = Dual::variables(b);
            for (i, row) in self.rows.iter().enumerate() {
                let fitted = model(&b, &row[1..]);
                residuals[i] = fitted.value - row[0];
                if let Some(jacobian) = &mut jacobian {
                    for j in 0..b.len() {
                        jacobian[(i, j)] = fitted.slopes[j];
                    }
                }
            }
        };
        nonlinear_least_squares(evaluate, self.rows.len(), start, Control::default())
    }
}

/// Half a unit in the last of 11 printed digits.
fn rounding(printed: f64) -> f64 {
    0.5 * libm::pow(10.0, libm::floor(libm::log10(printed.abs())) - 10.0)
}

fn polynomial(b: &[Dual], x: f64) -> Dual {
    (b.iter().rev()).fold(Dual::from(0.0), |sum, &b| sum * x + b)
}

/// Quotient of polynomials whose first `split` coefficients belong to the numerator. The constant of
/// the denominator is 1.
fn rational(b: &[Dual], split: usize, x: f64) -> Dual {
    polynomial(&b[..split], x) / (polynomial(&b[split..], x) * x + 1.0)
}

fn chwirut(b: &[Dual], x: &[f64]) -> Dual {
    (-b[0] * x[0]).exp() / (b[1] + b[2] * x[0])
}

fn lanczos(b: &[Dual], x: &[f64]) -> Dual {
    let term = |j: usize| b[j] * (-b[j + 1] * x[0]).exp();
    term(0) + term(2) + term(4)
}

fn gauss(b: &[Dual], x: &[f64]) -> Dual {
    let peak = |j: usize| {
        let z = (-b[j + 1] + x[0]) / b[j + 2];
        b[j] * (-(z * z)).exp()
    };
    b[0] * (-b[1] * x[0]).exp() + peak(2) + peak(5)
}

macro_rules! problems {
    ($($name:literal: $model:expr,)*) => {
        {
            let list: Vec<(&str, &str, Model)> = vec![
                $(($name, include_str!(concat!("../nist/", $name, ".dat")), $model),)*
            ];
            list
        }
    };
}

#[test]
fn certified_values() {
    let problems = problems! {
        "Bennett5": |b, x| b[0] * (b[1] + x[0]).pow(-Dual::from(1.0) / b[2]),
        "BoxBOD": |b, x| b[0] * (-(-b[1] * x[0]).exp() + 1.0),
        "Chwirut1": chwirut,
        "Chwirut2": chwirut,
        "DanWood": |b, x| b[0] * Dual::from(x[0]).pow(b[1]),
        "ENSO": |b, x| {
            let wave = |cosine: Dual, sine: Dual, angle: Dual| {
                cosine * angle.cos() + sine * angle.sin()
            };
            let angle = Dual::from(TAU * x[0]);
            b[0] + wave(b[1], b[2], angle / 12.0)
                + wave(b[4], b[5], angle / b[3])
                + wave(b[7], b[8], angle / b[6])
        },
        "Eckerle4": |b, x| {
            let z = (-b[2] + x[0]) / b[1];
            b[0] / b[1] * (z * z * -0.5).exp()
        },
        "Gauss1": gauss,
        "Gauss2": gauss,
        "Gauss3": gauss,
        "Hahn1": |b, x| rational(b, 4, x[0]),
        "Kirby2": |b, x| rational(b, 3, x[0]),
        "Lanczos1": lanczos,
        "Lanczos2": lanczos,
        "Lanczos3": lanczos,
        "MGH09": |b, x| {
            let square = x[0] * x[0];
            b[0] * (b[1] * x[0] + square) / (b[2] * x[0] + b[3] + square)
        },
        "MGH10": |b, x| b[0] * (b[1] / (b[2] + x[0])).exp(),
        "MGH17": |b, x| b[0] + b[1] * (-b[3] * x[0]).exp() + b[2] * (-b[4] * x[0]).exp(),
        "Misra1a": |b, x| b[0] * (-(-b[1] * x[0]).exp() + 1.0),
        "Misra1b": |b, x| {
            let base = b[1] * x[0] / 2.0 + 1.0;
            b[0] * (-(Dual::from(1.0) / (base * base)) + 1.0)
        },
        "Misra1c": |b, x| b[0] * (-(Dual::from(1.0) / (b[1] * 2.0 * x[0] + 1.0).sqrt()) + 1.0),
        "Misra1d": |b, x| b[0] * b[1] * x[0] / (b[1] * x[0] + 1.0),
        "Nelson": |b, x| b[0] - b[1] * x[0] * (-b[2] * x[1]).exp(),
        "Rat42": |b, x| b[0] / ((b[1] - b[2] * x[0]).exp() + 1.0),
        "Rat43": |b, x| {
            b[0] / ((b[1] - b[2] * x[0]).exp() + 1.0).pow(Dual::from(1.0) / b[3])
        },
        "Roszman1": |b, x| b[0] - b[1] * x[0] - (b[2] / (-b[3] + x[0])).atan() / PI,
        "Thurber": |b, x| rational(b, 4, x[0]),
    };
    let mut failures = Vec::new();
    for (name, text, model) in problems {
        let mut data = Dataset::parse(text);
        if name == "Nelson" {
            // The certified model describes the logarithm of the response.
            for row in &mut data.rows {
                row[0] = libm::log(row[0]);
            }
        }
        let p = data.certified.len();
        let degrees = (data.rows.len() - p) as f64;
        for (number, start) in data.starts.iter().chain([&data.certified]).enumerate() {
            let fit = match data.fit(model, start) {
                Ok(fit) => fit,
                Err(error) => {
                    failures.push(format!("{name}, start {number}: {error}"));
                    continue;
                }
            };
            let mut check = |what: String, value: f64, printed: f64, tolerance: f64| {
                let error = (value - printed).abs();
                if error.is_nan() || error > rounding(printed) + tolerance * printed.abs() {
                    let relative = error / printed.abs();
                    failures.push(format!(
                        "{name}, start {number}, {what}: {value:e}, not {printed:e} ({relative:e})"
                    ));
                }
            };
            for j in 0..p {
                check(format!("b{}", j + 1), fit.x[j], data.certified[j], 1e-10);
            }
            // The Lanczos1 residuals are rounding errors of the response, near 1e-13.
            let sum_tolerance = if name == "Lanczos1" { 1e-2 } else { 1e-10 };
            let sum = fit.residual_sum_of_squares;
            check(
                "sum".into(),
                sum,
                data.residual_sum_of_squares,
                sum_tolerance,
            );
            // Standard errors depend on the parameters at first order, and amplify their errors.
            let error_tolerance = match name {
                "Lanczos1" => 1e-2,
                "Bennett5" => 1e-6,
                "Lanczos2" | "Lanczos3" | "MGH10" => 1e-7,
                _ => 1e-9,
            };
            let inverse = fit.inverse_cross_product.unwrap();
            for j in 0..p {
                let error = (inverse[(j, j)] * sum / degrees).sqrt();
                let what = format!("se{}", j + 1);
                check(what, error, data.standard_errors[j], error_tolerance);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
