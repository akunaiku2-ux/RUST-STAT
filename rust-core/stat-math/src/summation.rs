//! Error-free transformations and compensated sums (Ogita, Rump and Oishi 2005,
//! doi:10.1137/030601818).
//!
//! A compensated result is as accurate as if it had been computed with twice the working precision
//! and then rounded.

/// Splits `a + b` into the rounded sum and its exact rounding error.
///
/// ```
/// let (sum, error) = stat_math::summation::two_sum(1.0, 1e-20);
/// assert_eq!((sum, error), (1.0, 1e-20));
/// ```
#[inline]
pub fn two_sum(a: f64, b: f64) -> (f64, f64) {
    let sum = a + b;
    let b_part = sum - a;
    let error = (a - (sum - b_part)) + (b - b_part);
    (sum, error)
}

/// Splits `a * b` into the rounded product and its exact rounding error.
///
/// Uses Dekker's splitting instead of a fused multiply-add, which is a slow library call on
/// processors without the instruction. The operands must stay below about `1e300`, and the product
/// must not be close to the underflow limit.
#[inline]
pub fn two_prod(a: f64, b: f64) -> (f64, f64) {
    let product = a * b;
    let (a_high, a_low) = split(a);
    let (b_high, b_low) = split(b);
    let error = a_low * b_low - (((product - a_high * b_high) - a_low * b_high) - a_high * b_low);
    (product, error)
}

#[inline]
fn split(a: f64) -> (f64, f64) {
    // 2^27 + 1 separates the 53-bit significand into two halves.
    let scaled = 134_217_729.0 * a;
    let high = scaled - (scaled - a);
    (high, a - high)
}

/// Compensated sum.
///
/// ```
/// assert_eq!(stat_math::summation::sum(&[1e16, 1.0, -1e16]), 1.0);
/// ```
pub fn sum(values: &[f64]) -> f64 {
    let mut total = 0.0;
    let mut correction = 0.0;
    for &value in values {
        let (next, error) = two_sum(total, value);
        total = next;
        correction += error;
    }
    total + correction
}

/// Compensated dot product.
///
/// # Panics
///
/// Panics if the lengths differ.
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!(a.len(), b.len(), "vectors of different lengths");
    let mut total = 0.0;
    let mut correction = 0.0;
    for (&x, &y) in a.iter().zip(b) {
        let (product, product_error) = two_prod(x, y);
        let (next, sum_error) = two_sum(total, product);
        total = next;
        correction += product_error + sum_error;
    }
    total + correction
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_prod_recovers_the_lost_bits() {
        // (1 + eps)^2 = 1 + 2 eps + eps^2; the last term does not fit into the product.
        let a = 1.0 + f64::EPSILON;
        let exact = (1.0 + 2.0 * f64::EPSILON, f64::EPSILON * f64::EPSILON);
        assert_eq!(two_prod(a, a), exact);
    }

    #[test]
    fn dot_survives_cancellation() {
        let a = [1e10, 1.0, -1e10];
        let b = [1e10, 1.0, 1e10];
        assert_eq!(dot(&a, &b), 1.0);
    }

    #[test]
    fn empty_input_gives_zero() {
        assert_eq!(sum(&[]), 0.0);
        assert_eq!(dot(&[], &[]), 0.0);
    }
}
