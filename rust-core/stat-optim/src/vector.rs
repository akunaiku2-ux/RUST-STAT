//! Vector operations. The parameter vectors are short, so plain loops are enough.

pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

pub fn norm(a: &[f64]) -> f64 {
    dot(a, a).sqrt()
}

/// `x + factor * p`.
pub fn shifted(x: &[f64], factor: f64, p: &[f64]) -> Vec<f64> {
    x.iter().zip(p).map(|(x, p)| x + factor * p).collect()
}

pub fn difference(a: &[f64], b: &[f64]) -> Vec<f64> {
    a.iter().zip(b).map(|(x, y)| x - y).collect()
}

pub fn all_finite(a: &[f64]) -> bool {
    a.iter().all(|x| x.is_finite())
}

/// Largest gradient component relative to the sizes of its parameter and of the function (Dennis and
/// Schnabel's relative gradient, with typical sizes of 1).
pub fn relative_gradient(x: &[f64], value: f64, gradient: &[f64]) -> f64 {
    let largest = x
        .iter()
        .zip(gradient)
        .fold(0.0_f64, |max, (x, g)| max.max(g.abs() * x.abs().max(1.0)));
    largest / value.abs().max(1.0)
}
