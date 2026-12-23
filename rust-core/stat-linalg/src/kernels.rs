//! Vector kernels.
//!
//! Every kernel has one body that is compiled twice on x86-64: for the baseline and for AVX2. The
//! body fixes the number of lanes and the order of the reduction, and Rust never fuses a
//! multiplication with an addition on its own, so both versions return the same bits.

const LANES: usize = 8;

#[inline(always)]
fn dot_body(a: &[f64], b: &[f64]) -> f64 {
    let n = a.len().min(b.len());
    let mut lanes = [0.0; LANES];
    let a_chunks = a[..n].chunks_exact(LANES);
    let b_chunks = b[..n].chunks_exact(LANES);
    let (a_rest, b_rest) = (a_chunks.remainder(), b_chunks.remainder());
    for (x, y) in a_chunks.zip(b_chunks) {
        for lane in 0..LANES {
            lanes[lane] += x[lane] * y[lane];
        }
    }
    for (lane, (x, y)) in a_rest.iter().zip(b_rest).enumerate() {
        lanes[lane] += x * y;
    }
    ((lanes[0] + lanes[4]) + (lanes[1] + lanes[5]))
        + ((lanes[2] + lanes[6]) + (lanes[3] + lanes[7]))
}

#[inline(always)]
fn axpy_body(factor: f64, x: &[f64], y: &mut [f64]) {
    for (target, &value) in y.iter_mut().zip(x) {
        *target += factor * value;
    }
}

#[inline(always)]
fn rotate_body(x: &mut [f64], y: &mut [f64], cosine: f64, sine: f64) {
    for (a, b) in x.iter_mut().zip(y) {
        let (old_a, old_b) = (*a, *b);
        *a = cosine * old_a + sine * old_b;
        *b = cosine * old_b - sine * old_a;
    }
}

#[cfg(target_arch = "x86_64")]
mod avx2 {
    #[target_feature(enable = "avx2")]
    pub fn dot(a: &[f64], b: &[f64]) -> f64 {
        super::dot_body(a, b)
    }

    #[target_feature(enable = "avx2")]
    pub fn axpy(factor: f64, x: &[f64], y: &mut [f64]) {
        super::axpy_body(factor, x, y);
    }

    #[target_feature(enable = "avx2")]
    pub fn rotate(x: &mut [f64], y: &mut [f64], cosine: f64, sine: f64) {
        super::rotate_body(x, y, cosine, sine);
    }
}

/// Dot product over the common length.
#[allow(unsafe_code)]
pub fn dot(a: &[f64], b: &[f64]) -> f64 {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor supports AVX2, which is the only requirement of the function.
        return unsafe { avx2::dot(a, b) };
    }
    dot_body(a, b)
}

/// `y += factor * x`.
#[allow(unsafe_code)]
pub fn axpy(factor: f64, x: &[f64], y: &mut [f64]) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor supports AVX2, which is the only requirement of the function.
        return unsafe { avx2::axpy(factor, x, y) };
    }
    axpy_body(factor, x, y);
}

/// Replaces `(x, y)` by `(c x + s y, c y - s x)`.
#[allow(unsafe_code)]
pub fn rotate(x: &mut [f64], y: &mut [f64], cosine: f64, sine: f64) {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        // SAFETY: the processor supports AVX2, which is the only requirement of the function.
        return unsafe { avx2::rotate(x, y, cosine, sine) };
    }
    rotate_body(x, y, cosine, sine);
}

pub fn max_abs(x: &[f64]) -> f64 {
    x.iter().fold(0.0_f64, |max, value| max.max(value.abs()))
}

/// Euclidean norm without overflow or harmful underflow.
pub fn norm(x: &[f64]) -> f64 {
    let max = max_abs(x);
    if max == 0.0 {
        0.0
    } else if (1e-140..1e140).contains(&max) {
        dot(x, x).sqrt()
    } else {
        let scale = power_of_two(max);
        let sum: f64 = x.iter().map(|v| (v / scale) * (v / scale)).sum();
        scale * sum.sqrt()
    }
}

/// Largest power of two not above a positive value. Dividing by it is exact, so scaling with it
/// does not add rounding error. Returns 1 for zero.
pub fn power_of_two(value: f64) -> f64 {
    if value == 0.0 {
        1.0
    } else if value < f64::MIN_POSITIVE {
        f64::MIN_POSITIVE
    } else {
        f64::from_bits(value.to_bits() & 0x7ff0_0000_0000_0000)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(n: usize, shift: f64) -> Vec<f64> {
        (0..n).map(|i| 1.0 / (i as f64 + shift) - 0.1).collect()
    }

    #[test]
    fn dispatched_kernels_match_the_portable_body_bit_for_bit() {
        for n in [0, 1, 7, 8, 9, 31, 257] {
            let (x, y) = (sample(n, 1.5), sample(n, 2.7));
            assert_eq!(dot(&x, &y).to_bits(), dot_body(&x, &y).to_bits());

            let (mut fast, mut plain) = (y.clone(), y.clone());
            axpy(0.3, &x, &mut fast);
            axpy_body(0.3, &x, &mut plain);
            assert_eq!(fast, plain);

            let (mut fast_x, mut fast_y) = (x.clone(), y.clone());
            let (mut plain_x, mut plain_y) = (x, y);
            rotate(&mut fast_x, &mut fast_y, 0.6, 0.8);
            rotate_body(&mut plain_x, &mut plain_y, 0.6, 0.8);
            assert_eq!((fast_x, fast_y), (plain_x, plain_y));
        }
    }

    #[test]
    fn norm_handles_extreme_magnitudes() {
        assert_eq!(norm(&[3.0, 4.0]), 5.0);
        assert!((norm(&[3e200, 4e200]) / 5e200 - 1.0).abs() < 1e-15);
        assert!((norm(&[3e-200, 4e-200]) / 5e-200 - 1.0).abs() < 1e-15);
        assert_eq!(norm(&[0.0, 0.0]), 0.0);
    }

    #[test]
    fn power_of_two_rounds_down() {
        assert_eq!(power_of_two(1.0), 1.0);
        assert_eq!(power_of_two(7.9), 4.0);
        assert_eq!(power_of_two(0.3), 0.25);
        assert_eq!(power_of_two(0.0), 1.0);
    }
}
