//! Householder reflections `H = I - tau v v^T` with `v[0] = 1`.

use crate::kernels;

/// Reduces `x` to `(beta, 0, ..., 0)`. On return `x[0] = beta`, the rest of `x` holds the tail of
/// `v`, and the result is `tau`.
pub fn reflect(x: &mut [f64]) -> f64 {
    let first = x[0];
    if x[1..].iter().all(|&value| value == 0.0) {
        return 0.0;
    }
    // The sign avoids cancellation in `first - beta`.
    let beta = -kernels::norm(x).copysign(first);
    let pivot = first - beta;
    for value in &mut x[1..] {
        *value /= pivot;
    }
    x[0] = beta;
    -pivot / beta
}

/// Applies `H` to `y`. `tail` is `v` without its leading 1.
pub fn apply(tail: &[f64], tau: f64, y: &mut [f64]) {
    if tau == 0.0 {
        return;
    }
    let (first, rest) = y.split_at_mut(1);
    let factor = tau * (first[0] + kernels::dot(tail, rest));
    first[0] -= factor;
    kernels::axpy(-factor, tail, rest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reflection_maps_the_vector_to_the_first_axis() {
        let x = [3.0, 4.0, 12.0];
        let mut v = x;
        let tau = reflect(&mut v);
        assert_eq!(v[0], -13.0);
        let mut y = x;
        apply(&v[1..], tau, &mut y);
        assert!((y[0] + 13.0).abs() < 1e-14);
        assert!(y[1].abs() < 1e-14 && y[2].abs() < 1e-14);
    }

    #[test]
    fn nothing_to_eliminate_gives_the_identity() {
        let mut x = [-2.0, 0.0];
        assert_eq!(reflect(&mut x), 0.0);
        assert_eq!(x, [-2.0, 0.0]);
    }
}
